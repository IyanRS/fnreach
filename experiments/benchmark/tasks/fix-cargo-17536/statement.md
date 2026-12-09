# Config keys for and targets with dots in its name.

### Problem

I'm trying to compile rust program for the "thumbv8m.main-none-eabi" target and apparently cannot understand how to specify various configs for this target in `.cargo/config.toml` file in `[target."thumbv8m.main-none-eabi"]` table.

Lets say I want to test new fancy `/usr/bin/false` linker with my program. So I'm creating `.cargo/config.toml` in the root of the project with following content:
```toml
[target."thumbv8m.main-none-eabi"]
"linker" = "/usr/bin/false"
```
and running compilation for the `thumbv8m.main-none-eabi` target:
```
$ cargo build -v --target thumbv8m.main-none-eabi
   Compiling cortex-m33 v0.0.1 (/home/kamil/code/test/cortex-m33)
     Running `rustc --crate-name cortex_m33 --edition=2021 src/main.rs --error-format=json --json=diagnostic-rendered-ansi,artifacts,future-incompat --diagnostic-width=380 --crate-type bin --emit=dep-info,link -C panic=abort -C embed-bitcode=no -C debuginfo=2 --check-cfg 'cfg(docsrs,test)' --check-cfg 'cfg(feature, values())' -C metadata=58ca4f7134653c7f -C extra-filename=-3b13f08da6609273 --out-dir /home/kamil/code/test/cortex-m33/target/thumbv8m.main-none-eabi/debug/deps --target thumbv8m.main-none-eabi -C incremental=/home/kamil/code/test/cortex-m33/target/thumbv8m.main-none-eabi/debug/incremental -L dependency=/home/kamil/code/test/cortex-m33/target/thumbv8m.main-none-eabi/debug/deps -L dependency=/home/kamil/code/test/cortex-m33/target/debug/deps`
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.68s
```
For some reason cargo does not pass the `/usr/bin/false` linker to the `rustc`.

At the same time if I'm specifying the same config for the `thumbv7m-none-eabi` target:
```toml
[target."thumbv7m-none-eabi"]
"linker" = "/usr/bin/false"
``` 

cargo uses correct linker:
```
$ cargo build -v --target thumbv7m-none-eabi
   Compiling cortex-m3 v0.1.0 (/home/kamil/code/test/cortex-m3)
     Running `rustc --crate-name cortex_m3 --edition=2021 src/main.rs --error-format=json --json=diagnostic-rendered-ansi,artifacts,future-incompat --diagnostic-width=380 --crate-type bin --emit=dep-info,link -C panic=abort -C embed-bitcode=no -C debuginfo=2 --check-cfg 'cfg(docsrs,test)' --check-cfg 'cfg(feature, values())' -C metadata=400f54e48fcd3f1f -C extra-filename=-e46df0b3d5d7b4af --out-dir /home/kamil/code/test/cortex-m3/target/thumbv7m-none-eabi/debug/deps --target thumbv7m-none-eabi -C linker=/usr/bin/false -C incremental=/home/kamil/code/test/cortex-m3/target/thumbv7m-none-eabi/debug/incremental -L dependency=/home/kamil/code/test/cortex-m3/target/thumbv7m-none-eabi/debug/deps -L dependency=/home/kamil/code/test/cortex-m3/target/debug/deps`
error: linker `/usr/bin/false` not found
  |
  = note: No such file or directory (os error 2)

error: could not compile `cortex-m3` (bin "cortex-m3") due to 1 previous error

Caused by:
  process didn't exit successfully: `rustc --crate-name cortex_m3 --edition=2021 src/main.rs --error-format=json --json=diagnostic-rendered-ansi,artifacts,future-incompat --diagnostic-width=380 --crate-type bin --emit=dep-info,link -C panic=abort -C embed-bitcode=no -C debuginfo=2 --check-cfg 'cfg(docsrs,test)' --check-cfg 'cfg(feature, values())' -C metadata=400f54e48fcd3f1f -C extra-filename=-e46df0b3d5d7b4af --out-dir /home/kamil/code/test/cortex-m3/target/thumbv7m-none-eabi/debug/deps --target thumbv7m-none-eabi -C linker=/usr/bin/false -C incremental=/home/kamil/code/test/cortex-m3/target/thumbv7m-none-eabi/debug/incremental -L dependency=/home/kamil/code/test/cortex-m3/target/thumbv7m-none-eabi/debug/deps -L dependency=/home/kamil/code/test/cortex-m3/target/debug/deps` (exit status: 1)
```

Probably the issue is the way cargo encodes the configuration option keys to retrieve the configuration value:
https://github.com/rust-lang/cargo/blob/51d077c582e15442f731a81ae79e71cd71e86433/src/cargo/util/context/target.rs#L124-L127
It first create `target.thumbv8m.main-none-eabi.linker` string and [then split it by `.` char](https://github.com/rust-lang/cargo/blob/51d077c582e15442f731a81ae79e71cd71e86433/src/cargo/util/context/key.rs#L42) which obviously create wrong table in config file.

### Steps

1. Create simple embedded rust program.
    - `main.rs`

            #![no_std]
            #![no_main]

            use cortex_m_rt::entry;
            use panic_halt as _;

            #[entry]
            fn main() -> ! {
                loop {}
            }

    - `Cargo.toml`

            [package]
            name = "cortex-m33"
            version = "0.1.0"
            edition = "2021"

            [dependencies]
            cortex-m-rt = "0.7"
            panic-halt = "0.2"

    - `.cargo/config.toml`

            [build]
            target = "thumbv8m.main-none-eabi"

            [target."thumbv8m.main-none-eabi"]
            "linker" = "/usr/bin/false"

2. Prepare rustc for the cross-compilation for `thumbv8m.main-none-eabi` target: `rustup target add thumbv8m.main-none-eabi`.
3. Run build with `cargo build -v` and see that cargo do not pass `-C linker=/usr/bin/false` to the `rustc`.

### Possible Solution(s)

Probably crate code should not pass path to the config option as a string but as a parsed ConfigKey when querying config values.

### Notes

_No response_

### Version

```text
$ cargo version --verbose
cargo 1.88.0 (873a06493 2025-05-10)
release: 1.88.0
commit-hash: 873a0649350c486caf67be772828a4f36bb4734c
commit-date: 2025-05-10
host: x86_64-unknown-linux-gnu
libgit2: 1.9.0 (sys:0.20.0 vendored)
libcurl: 8.14.1 (sys:0.4.80+curl-8.12.1 system ssl:OpenSSL/3.5.1)
os: NixOS 25.5.0 [64-bit]
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/config.rs b/tests/testsuite/config.rs
index bd45c425e..d3fb95bfc 100644
--- a/tests/testsuite/config.rs
+++ b/tests/testsuite/config.rs
@@ -2643,3 +2643,85 @@ embed-metadata = false
         .unwrap();
     assert!(!value);
 }
+
+#[cargo_test]
+fn quoted_dotted_key_table() {
+    write_config_toml(
+        r#"
+[target."some.dotted.tuple"]
+linker = "foo"
+"#,
+    );
+
+    let gctx = new_gctx();
+
+    let cfg = gctx.target_cfg_tuple("some.dotted.tuple").unwrap();
+    assert!(cfg.linker.is_some(), "{cfg:?}");
+
+    let output = read_output(gctx);
+    let expected = str![""];
+    assert_e2e().eq(&output, expected);
+}
+
+#[cargo_test]
+fn unquoted_dotted_key_table() {
+    write_config_toml(
+        r#"
+[target.some.dotted.tuple]
+linker = "foo"
+"#,
+    );
+
+    let gctx = new_gctx();
+
+    let cfg = gctx.target_cfg_tuple("some.dotted.tuple").unwrap();
+    assert!(cfg.linker.is_none(), "{cfg:?}");
+
+    let output = read_output(gctx);
+    let expected = str![[r#"
+[WARNING] unused config table `[target.some.dotted.tuple]`
+  |
+  = [HELP] to configure `some.dotted.tuple`, quote the key like `[target."some.dotted.tuple"]`
+
+"#]];
+    assert_e2e().eq(&output, expected);
+}
+
+#[cargo_test]
+fn unquoted_dotted_key_table_known_tuple() {
+    write_config_toml(
+        r#"
+[target.thumbv8m.main-none-eabihf]
+linker = "foo"
+"#,
+    );
+
+    let gctx = new_gctx();
+
+    let cfg = gctx.target_cfg_tuple("thumbv8m.main-none-eabihf").unwrap();
+    assert!(cfg.linker.is_some(), "{cfg:?}");
+
+    let output = read_output(gctx);
+    let expected = str![[r#"
+[WARNING] reading config from `[target.thumbv8m.main-none-eabihf]`
+  |
+  = [NOTE] `[target.thumbv8m.main-none-eabihf]` will be ignored or error in a future version
+  = [HELP] to configure `thumbv8m.main-none-eabihf`, quote the key like `[target."thumbv8m.main-none-eabihf"]`
+
+"#]];
+    assert_e2e().eq(&output, expected);
+}
+
+#[cargo_test]
+fn dotted_key_env() {
+    let gctx = GlobalContextBuilder::new()
+        .env("CARGO_TARGET_SOME_DOTTED_TUPLE_LINKER", "foo")
+        .build();
+
+    let cfg = gctx.target_cfg_tuple("some.dotted.tuple").unwrap();
+    assert!(cfg.linker.is_some(), "{cfg:?}");
+
+    let output = read_output(gctx);
+    let expected = str![""];
+    assert_e2e().eq(&output, expected);
+}
```
