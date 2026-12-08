"""Run a command as another local Windows account, in the background (no window, no sign-in).

Used when BENCH_RUN_AS is set on Windows: the model's builds and tests run as that account
(see winagent/README.md), while the harness keeps running as the signed-in user. The password
comes from Windows Credential Manager (generic credential BENCH_CRED, default "lodbench-agent"),
written there by winagent/create-account.ps1.

Every process tree runs inside a job object that the harness owns, so a timeout, or a test
that leaves processes behind, is cleaned up with one call. The signed-in user could not kill
another account's processes otherwise.
"""
from __future__ import annotations

import ctypes
import os
import subprocess
import tempfile
from ctypes import wintypes
from pathlib import Path

advapi32 = ctypes.WinDLL("advapi32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

LOGON_WITH_PROFILE = 0x1
CREATE_SUSPENDED = 0x4
CREATE_UNICODE_ENVIRONMENT = 0x400
CREATE_NO_WINDOW = 0x08000000
BELOW_NORMAL_PRIORITY_CLASS = 0x4000
STARTF_USESTDHANDLES = 0x100
STARTF_USESHOWWINDOW = 0x1
WAIT_TIMEOUT = 0x102
JobObjectExtendedLimitInformation = 9
JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x2000
HANDLE_FLAG_INHERIT = 0x1
CRED_TYPE_GENERIC = 1


class STARTUPINFOW(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("lpReserved", wintypes.LPWSTR), ("lpDesktop", wintypes.LPWSTR),
                ("lpTitle", wintypes.LPWSTR), ("dwX", wintypes.DWORD), ("dwY", wintypes.DWORD),
                ("dwXSize", wintypes.DWORD), ("dwYSize", wintypes.DWORD), ("dwXCountChars", wintypes.DWORD),
                ("dwYCountChars", wintypes.DWORD), ("dwFillAttribute", wintypes.DWORD),
                ("dwFlags", wintypes.DWORD), ("wShowWindow", wintypes.WORD), ("cbReserved2", wintypes.WORD),
                ("lpReserved2", ctypes.c_void_p), ("hStdInput", wintypes.HANDLE),
                ("hStdOutput", wintypes.HANDLE), ("hStdError", wintypes.HANDLE)]


class PROCESS_INFORMATION(ctypes.Structure):
    _fields_ = [("hProcess", wintypes.HANDLE), ("hThread", wintypes.HANDLE),
                ("dwProcessId", wintypes.DWORD), ("dwThreadId", wintypes.DWORD)]


class IO_COUNTERS(ctypes.Structure):
    _fields_ = [(n, ctypes.c_ulonglong) for n in ("r", "w", "o", "rb", "wb", "ob")]


class JOBOBJECT_BASIC_LIMIT_INFORMATION(ctypes.Structure):
    _fields_ = [("PerProcessUserTimeLimit", ctypes.c_longlong), ("PerJobUserTimeLimit", ctypes.c_longlong),
                ("LimitFlags", wintypes.DWORD), ("MinimumWorkingSetSize", ctypes.c_size_t),
                ("MaximumWorkingSetSize", ctypes.c_size_t), ("ActiveProcessLimit", wintypes.DWORD),
                ("Affinity", ctypes.c_size_t), ("PriorityClass", wintypes.DWORD),
                ("SchedulingClass", wintypes.DWORD)]


class JOBOBJECT_EXTENDED_LIMIT_INFORMATION(ctypes.Structure):
    _fields_ = [("BasicLimitInformation", JOBOBJECT_BASIC_LIMIT_INFORMATION), ("IoInfo", IO_COUNTERS),
                ("ProcessMemoryLimit", ctypes.c_size_t), ("JobMemoryLimit", ctypes.c_size_t),
                ("PeakProcessMemoryUsed", ctypes.c_size_t), ("PeakJobMemoryUsed", ctypes.c_size_t)]


class CREDENTIALW(ctypes.Structure):
    _fields_ = [("Flags", wintypes.DWORD), ("Type", wintypes.DWORD), ("TargetName", wintypes.LPWSTR),
                ("Comment", wintypes.LPWSTR), ("LastWritten", wintypes.FILETIME),
                ("CredentialBlobSize", wintypes.DWORD), ("CredentialBlob", ctypes.POINTER(ctypes.c_ubyte)),
                ("Persist", wintypes.DWORD), ("AttributeCount", wintypes.DWORD), ("Attributes", ctypes.c_void_p),
                ("TargetAlias", wintypes.LPWSTR), ("UserName", wintypes.LPWSTR)]


advapi32.CreateProcessWithLogonW.argtypes = [
    wintypes.LPCWSTR, wintypes.LPCWSTR, wintypes.LPCWSTR, wintypes.DWORD, wintypes.LPCWSTR, wintypes.LPWSTR,
    wintypes.DWORD, ctypes.c_void_p, wintypes.LPCWSTR, ctypes.POINTER(STARTUPINFOW),
    ctypes.POINTER(PROCESS_INFORMATION)]
advapi32.CredReadW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD,
                               ctypes.POINTER(ctypes.POINTER(CREDENTIALW))]
advapi32.CredFree.argtypes = [ctypes.c_void_p]
kernel32.CreateJobObjectW.restype = wintypes.HANDLE
kernel32.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
kernel32.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
kernel32.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
kernel32.TerminateJobObject.argtypes = [wintypes.HANDLE, wintypes.UINT]
kernel32.ResumeThread.argtypes = [wintypes.HANDLE]
kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
kernel32.WaitForSingleObject.restype = wintypes.DWORD
kernel32.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
kernel32.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]
kernel32.SetHandleInformation.argtypes = [wintypes.HANDLE, wintypes.DWORD, wintypes.DWORD]


def _check(ok, what: str):
    if not ok:
        raise OSError(ctypes.get_last_error(), f"{what} failed: {ctypes.FormatError(ctypes.get_last_error())}")


def read_credential(target: str) -> tuple[str, str]:
    """(user name, password) of a generic credential in the signed-in user's Credential Manager."""
    p = ctypes.POINTER(CREDENTIALW)()
    _check(advapi32.CredReadW(target, CRED_TYPE_GENERIC, 0, ctypes.byref(p)), f"reading credential {target!r}")
    try:
        c = p.contents
        blob = ctypes.string_at(c.CredentialBlob, c.CredentialBlobSize)
        return c.UserName, blob.decode("utf-16-le")
    finally:
        advapi32.CredFree(p)


def _env_block(env: dict) -> ctypes.Array:
    s = "".join(f"{k}={v}\0" for k, v in sorted(env.items(), key=lambda kv: kv[0].upper())) + "\0"
    return ctypes.create_unicode_buffer(s, len(s))


def run_as(args: list[str], cwd: Path, env: dict, timeout: float, input: bytes | None = None,
           cred_target: str = os.environ.get("BENCH_CRED", "lodbench-agent")) -> subprocess.CompletedProcess:
    """Run `args` as the credential's account with exactly `env`, below-normal priority, output
    captured. Raises subprocess.TimeoutExpired after killing the whole process tree."""
    import msvcrt
    user, password = read_credential(cred_target)
    # stdio goes through files in the harness's own temp dir; the child only gets the handles
    out_f, err_f, in_f = tempfile.TemporaryFile(), tempfile.TemporaryFile(), tempfile.TemporaryFile()
    if input:
        in_f.write(input); in_f.flush(); in_f.seek(0)
    h_in, h_out, h_err = (msvcrt.get_osfhandle(f.fileno()) for f in (in_f, out_f, err_f))
    for h in (h_in, h_out, h_err):
        _check(kernel32.SetHandleInformation(h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT), "SetHandleInformation")

    si = STARTUPINFOW()
    si.cb = ctypes.sizeof(si)
    si.dwFlags = STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW
    si.wShowWindow = 0
    si.hStdInput = h_in
    si.hStdOutput = h_out
    si.hStdError = h_err
    pi = PROCESS_INFORMATION()
    cmdline = ctypes.create_unicode_buffer(subprocess.list2cmdline([str(a) for a in args]))
    envb = _env_block(env)
    flags = CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT | CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS

    job = kernel32.CreateJobObjectW(None, None)
    _check(job, "CreateJobObject")
    try:
        lim = JOBOBJECT_EXTENDED_LIMIT_INFORMATION()
        lim.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        _check(kernel32.SetInformationJobObject(job, JobObjectExtendedLimitInformation, ctypes.byref(lim),
                                                ctypes.sizeof(lim)), "SetInformationJobObject")
        _check(advapi32.CreateProcessWithLogonW(user, ".", password, LOGON_WITH_PROFILE, None, cmdline, flags,
                                                envb, str(cwd), ctypes.byref(si), ctypes.byref(pi)),
               f"starting {args[0]} as {user}")
        try:
            if not kernel32.AssignProcessToJobObject(job, pi.hProcess):
                kernel32.TerminateProcess(pi.hProcess, 1)
                _check(False, "AssignProcessToJobObject")
            kernel32.ResumeThread(pi.hThread)
            ms = int(timeout * 1000)
            timed_out = kernel32.WaitForSingleObject(pi.hProcess, ms) == WAIT_TIMEOUT
            code = wintypes.DWORD()
            kernel32.GetExitCodeProcess(pi.hProcess, ctypes.byref(code))
        finally:
            kernel32.CloseHandle(pi.hThread)
            kernel32.CloseHandle(pi.hProcess)
    finally:
        # kills the process if it timed out, and anything it left running (e.g. a hung test)
        kernel32.TerminateJobObject(job, 1)
        kernel32.CloseHandle(job)

    out_f.seek(0); err_f.seek(0)
    stdout, stderr = out_f.read(), err_f.read()
    out_f.close(); err_f.close(); in_f.close()
    if timed_out:
        raise subprocess.TimeoutExpired(args, timeout, output=stdout, stderr=stderr)
    return subprocess.CompletedProcess(args, code.value, stdout, stderr)


if __name__ == "__main__":   # quick manual check: python -m bench.winrun whoami
    import sys
    e = {k: v for k, v in os.environ.items() if k.upper() in ("SYSTEMROOT", "WINDIR", "PATH", "COMSPEC")}
    r = run_as(sys.argv[1:] or ["whoami"], Path(os.environ.get("SystemRoot", r"C:\Windows")), e, 60)
    print("exit", r.returncode)
    print(r.stdout.decode(errors="replace"), r.stderr.decode(errors="replace"))
