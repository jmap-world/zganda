// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The slow group's tests of the runtime: the handle driven by the press, with the helper
//! started as a child process (spec §13.2).

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use zganda_app::{Event, ViewModel};
    use zganda_runtime::{RuntimeError, RuntimeHandle};

    /// `zganda-render` in the target directory. Cargo gives no stable way to depend on another
    /// package's binary, so `just test-slow` builds the binaries first, and this looks for
    /// the nearest directory above this test's executable that holds one: Cargo 1.100 puts the
    /// test in `target/<profile>/build/zganda-runtime/<hash>/out/`, older Cargo in
    /// `target/<profile>/deps/`, and the binaries in `target/<profile>/` either way.
    fn render_path() -> PathBuf {
        let exe = std::env::current_exe().unwrap();
        let name = format!("zganda-render{}", std::env::consts::EXE_SUFFIX);
        exe.ancestors()
            .skip(1)
            .map(|dir| dir.join(&name))
            .find(|candidate| candidate.is_file())
            .unwrap_or_else(|| {
                panic!(
                    "no {name} above {}: build the workspace's binaries first \
                     (`just test-slow` does)",
                    exe.display()
                )
            })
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
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "zganda-runtime-slow-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("exits-early");
        fs::write(&script, "#!/bin/sh\nexit 3\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();

        let (handle, views) = start(script);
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
        let (handle, views) = start(render_path());
        let began = Instant::now();
        for _ in 0..100 {
            handle.send(Event::Pressed);
        }
        let sending = began.elapsed();
        // `stop` drains the queue and joins the thread; a panic in `on_change` would fail here.
        handle.stop();
        assert!(
            sending < Duration::from_millis(50),
            "100 sends took {sending:?}; send must not wait for the thread"
        );
        let last = views.try_iter().last().expect("no view model was sent");
        assert_eq!(
            last,
            ViewModel {
                service_answer: Some(42),
                helper_bytes: Some(6),
                helper_error: None
            }
        );
    }
}
