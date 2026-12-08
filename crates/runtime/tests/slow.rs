// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The slow group's tests of the runtime: the handle driven by the press, with the helper
//! started as a child process (spec §13.2).

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::{self, Receiver};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use zganda_app::{Event, ViewModel};
    use zganda_runtime::{RuntimeError, RuntimeHandle};

    /// `zganda-render` in the target profile directory. Cargo gives no stable way to depend on
    /// another package's binary, so `just test-slow` builds the binaries first. The profile
    /// directory is the ancestor of this test's executable whose parent holds Cargo's
    /// `CACHEDIR.TAG` (`target/<profile>/`): Cargo 1.100 puts the test in
    /// `target/<profile>/build/zganda-runtime/<hash>/out/`, older Cargo in
    /// `target/<profile>/deps/`. Only that directory is looked in, never one above it.
    fn render_path() -> PathBuf {
        let exe = std::env::current_exe().unwrap();
        let profile_dir = exe
            .ancestors()
            .find(|dir| {
                dir.parent()
                    .is_some_and(|parent| parent.join("CACHEDIR.TAG").is_file())
            })
            .unwrap_or_else(|| panic!("no target directory above {}", exe.display()));
        let render = profile_dir.join(format!("zganda-render{}", std::env::consts::EXE_SUFFIX));
        assert!(
            render.is_file(),
            "{} is missing: build the workspace's binaries first (`just test-slow` does)",
            render.display()
        );
        render
    }

    /// A directory of this test's own under the system's temporary directory.
    fn temp_dir(purpose: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "zganda-runtime-slow-{purpose}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Writes an executable shell script named `name` into `dir`.
    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// Starts the runtime with `helper`, its view models arriving on the returned channel.
    fn start(helper: PathBuf) -> (RuntimeHandle, Receiver<ViewModel>) {
        let (sender, views) = mpsc::channel();
        let handle =
            RuntimeHandle::start(helper, Box::new(move |view| sender.send(view).unwrap())).unwrap();
        (handle, views)
    }

    /// Waits up to ten seconds for a view model that `done` accepts.
    fn wait_for(views: &Receiver<ViewModel>, done: impl Fn(&ViewModel) -> bool) -> ViewModel {
        let began = Instant::now();
        loop {
            let left = Duration::from_secs(10).saturating_sub(began.elapsed());
            let view = views
                .recv_timeout(left)
                .expect("no finished view model within 10 s");
            if done(&view) {
                return view;
            }
        }
    }

    #[test]
    fn press_reaches_service_and_helper() {
        let (handle, views) = start(render_path());
        handle.send(Event::Pressed);
        let view = wait_for(&views, |view| {
            view.helper_error.is_some()
                || (view.service_answer.is_some() && view.helper_bytes.is_some())
        });
        handle.stop();
        assert_eq!(
            view,
            ViewModel {
                service_answer: Some(42),
                helper_bytes: Some(6),
                helper_error: None
            }
        );
    }

    #[test]
    fn missing_helper_is_an_error() {
        let missing = PathBuf::from("/nonexistent/zganda-render");
        let result = RuntimeHandle::start(missing.clone(), Box::new(|_view| {}));
        assert_eq!(
            result.map(|_handle| ()),
            Err(RuntimeError::HelperMissing(missing))
        );
    }

    #[test]
    fn helper_that_exits_early_is_reported() {
        let dir = temp_dir("exits-early");
        let helper = script(&dir, "exits-early", "exit 3\n");

        let (handle, views) = start(helper);
        handle.send(Event::Pressed);
        let view = wait_for(&views, |view| view.helper_error.is_some());
        handle.stop();
        fs::remove_dir_all(&dir).unwrap();

        let error = view.helper_error.unwrap();
        assert!(
            error.contains("exit status: 3"),
            "the error does not name the exit status: {error}"
        );
        assert!(!error.contains('\n'), "the error is not one line: {error}");
        assert_eq!(view.helper_bytes, None);
    }

    #[test]
    fn presses_are_processed_in_order() {
        // `Event::Pressed` carries nothing, so each press is made visible by its helper run: the
        // script appends its run number to a log and answers with it. Presses taken one at a
        // time, none dropped, give the answers 1 to 100 in order, in the log and the views.
        let dir = temp_dir("in-order");
        let log = dir.join("runs.log");
        let body = format!(
            "cat > /dev/null\nrun=$(( $(wc -l < '{log}' 2>/dev/null || echo 0) + 1 ))\n\
             echo \"$run\" >> '{log}'\necho \"$run\"\n",
            log = log.display()
        );
        let helper = script(&dir, "counts-runs", &body);

        let (handle, receiver) = start(helper);
        let began = Instant::now();
        for _ in 0_u32..100 {
            handle.send(Event::Pressed);
        }
        let sending = began.elapsed();
        // `stop` drains the queue and joins the thread; a panic in `on_change` would fail here.
        handle.stop();
        let runs = fs::read_to_string(&log).unwrap();
        fs::remove_dir_all(&dir).unwrap();

        assert!(
            sending < Duration::from_millis(50),
            "100 sends took {sending:?}; send must not wait for the thread"
        );
        let expected: Vec<u64> = (1..=100).collect();
        let logged: Vec<u64> = runs
            .lines()
            .map(|line| line.trim().parse().unwrap())
            .collect();
        assert_eq!(logged, expected, "the helper's log");
        let views: Vec<ViewModel> = receiver.try_iter().collect();
        assert!(
            views
                .iter()
                .all(|view| view.service_answer == Some(42) && view.helper_error.is_none()),
            "{views:?}"
        );
        let answered: Vec<u64> = views.iter().filter_map(|view| view.helper_bytes).collect();
        assert_eq!(
            answered, expected,
            "the helper's answers, as the views showed them"
        );
    }
}
