# Associate `--message-format=json` with session ID from `-Zbuild-analysis`

### Problem

Before `-Zbuild-analysis`, if people wanted to analyze `cargo build` information, they usually invoked Cargo with `--message-format=json`, captured stdout, and did live or post analysis.

Now with `-Zbuild-analysis`, the new structured logging system, Cargo has two similar systems emitting build information. While at the moment `--message-format=json` is closer to the actual compiler invocation, there are still overlaps between them. We plan to design around either unifying them, or having a clear principle for what message goes where. There was <https://github.com/rust-lang/cargo/pull/16418>, which did a dumb, simple pull request that redirected logs as stdout messages, and vice versa, without thinking more deeply about that question. The pull request was just speculation, and we didn't know if it was really useful, hence it was closed.

However, on Zulip one user [pointed out](https://rust-lang.zulipchat.com/#narrow/channel/246057-t-cargo/topic/no.20easy.20way.20to.20get.20raw.20timing.20info.20from.20builds.20anymore) that the removal of `--timings=json` without any alternative makes real-time timings analysis harder. There is no programmatic way to connect the build you just ran with a log file in `~/.cargo/log`.

While the design space of log/message unification is much larger than this problem, we may want to provide a short-term solution that also gives us a better foundation to solicit feedback for different use cases


### Proposed Solution

For a short term workaround to unblock people to do more experiments, we might want to

* either emit `LogMessage::BuildStarted` as a [JSON message](https://github.com/rust-lang/cargo/blob/fe2f314aef06e688a9517da1ac0577bb1854d01f/src/cargo/util/machine_message.rs),
* or we add a new build-started JSON message with the run ID.

Either way, that enables user to associate them.

Note that everything should behind `-Zbuild-analysis`. If the nightly flag is not enabled, Cargo must not emit any new fields.

### Notes

_No response_

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/build_analysis.rs b/tests/testsuite/build_analysis.rs
index 458461bf7..4ec5d87aa 100644
--- a/tests/testsuite/build_analysis.rs
+++ b/tests/testsuite/build_analysis.rs
@@ -719,6 +719,39 @@ fn log_msg_resolution_events() {
     );
 }
 
+#[cargo_test]
+fn json_message_build_started_with_run_id() {
+    let p = project()
+        .file("Cargo.toml", &basic_manifest("foo", "0.0.0"))
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("check -Zbuild-analysis --message-format=json")
+        .env("CARGO_BUILD_ANALYSIS_ENABLED", "true")
+        .masquerade_as_nightly_cargo(&["build-analysis"])
+        .with_stdout_data(
+            str![[r#"
+[
+  {
+    "reason": "build-started",
+    "run_id": "[..]T[..]Z-[..]"
+  },
+  {
+    "reason": "compiler-artifact",
+    "...": "{...}"
+  },
+  {
+    "reason": "build-finished",
+    "success": true
+  }
+]
+"#]]
+            .is_json()
+            .against_jsonlines(),
+        )
+        .run();
+}
+
 fn get_log(idx: usize) -> String {
     std::fs::read_to_string(log_file(idx)).unwrap()
 }
```
