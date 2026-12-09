# One-time setup of the Windows account that runs the model's builds and tests.
# Run elevated (it is started with an admin prompt). You choose the password; it is stored only
# in your Windows Credential Manager (generic credential "lodbench-agent"), where the harness
# reads it to start processes as lodagent. Nobody needs to sign in to the account.
#
# Undo:  Remove-LocalUser lodagent
#        Remove-NetFirewallRule -DisplayName "lodbench: block lodagent outbound"
#        cmdkey /delete:lodbench-agent
$ErrorActionPreference = "Stop"
$name = "lodagent"

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class LodCred {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct CREDENTIAL {
        public int Flags; public int Type; public string TargetName; public string Comment;
        public long LastWritten; public int CredentialBlobSize; public IntPtr CredentialBlob;
        public int Persist; public int AttributeCount; public IntPtr Attributes;
        public string TargetAlias; public string UserName;
    }
    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    public static extern bool CredWrite(ref CREDENTIAL c, int flags);
}
"@

Write-Host "Setting up the '$name' account for the fxmap benchmark." -ForegroundColor Cyan
if (Get-LocalUser -Name $name -ErrorAction SilentlyContinue) {
    Write-Host "The account already exists; only the password store and firewall rule are refreshed."
}

while ($true) {
    $p1 = Read-Host -AsSecureString "Choose a password for $name"
    $p2 = Read-Host -AsSecureString "Type it again"
    $b1 = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($p1)
    $b2 = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($p2)
    $same = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($b1) -ceq [Runtime.InteropServices.Marshal]::PtrToStringBSTR($b2)
    $empty = $p1.Length -eq 0
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($b1); [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($b2)
    if ($same -and -not $empty) { break }
    Write-Host "The passwords differ or are empty. Try again." -ForegroundColor Yellow
}

try {
    if (Get-LocalUser -Name $name -ErrorAction SilentlyContinue) {
        Set-LocalUser -Name $name -Password $p1
    } else {
        New-LocalUser -Name $name -Password $p1 -PasswordNeverExpires -UserMayNotChangePassword `
            -Description "fxmap benchmark builds and tests" | Out-Null   # at most 48 characters
        Add-LocalGroupMember -SID "S-1-5-32-545" -Member $name   # Users (standard, not admin)
    }
    Write-Host "ok    account $name (standard user)" -ForegroundColor Green
} catch {
    $msg = "FAIL  account: $($_.Exception.GetType().FullName): $($_.Exception.Message)"
    Write-Host $msg -ForegroundColor Red
    # the error text (never the password) for the harness user to read afterwards
    Set-Content -Path "$PSScriptRoot\create-account.log" -Value $msg -Encoding UTF8
    Read-Host "Press Enter to close"; exit 1
}

# Store the password for the harness (Credential Manager, generic credential, this PC only).
$ptr = [Runtime.InteropServices.Marshal]::SecureStringToGlobalAllocUnicode($p1)
try {
    $c = New-Object LodCred+CREDENTIAL
    $c.Type = 1; $c.Persist = 2; $c.TargetName = "lodbench-agent"; $c.UserName = $name
    $c.Comment = "Password of the lodagent account (fxmap benchmark harness)"
    $c.CredentialBlob = $ptr; $c.CredentialBlobSize = $p1.Length * 2
    if ([LodCred]::CredWrite([ref]$c, 0)) { Write-Host "ok    password stored in Credential Manager (lodbench-agent)" -ForegroundColor Green }
    else { Write-Host "FAIL  storing the password: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())" -ForegroundColor Red }
} finally { [Runtime.InteropServices.Marshal]::ZeroFreeGlobalAllocUnicode($ptr) }

# Block all outgoing network traffic of processes that run as lodagent.
try {
    $sid = (Get-LocalUser -Name $name).SID.Value
    Get-NetFirewallRule -DisplayName "lodbench: block lodagent outbound" -ErrorAction SilentlyContinue | Remove-NetFirewallRule
    New-NetFirewallRule -DisplayName "lodbench: block lodagent outbound" -Direction Outbound -Action Block `
        -LocalUser "D:(A;;CC;;;$sid)" -Profile Any | Out-Null
    Write-Host "ok    firewall rule: block outbound traffic of $name" -ForegroundColor Green
} catch {
    Write-Host "FAIL  firewall rule: $($_.Exception.Message)" -ForegroundColor Red
}

Write-Host "`nDone. You can close this window." -ForegroundColor Cyan
Read-Host "Press Enter to close"
