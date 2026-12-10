//! The optional box is an owned foreground child, as with the desktop Studio
//! supervisor. Exit or a failed startup reaps it and leaves the shell running.

use std::{
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, RecvTimeoutError, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use url::Url;

pub struct Sidecar {
    stop: Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl Sidecar {
    pub fn start(url: &Url) -> Option<Self> {
        let path = Path::new(option_env!("BOX_SIDECAR")?);
        let Some(port) = sidecar_port(url) else {
            eprintln!("box sidecar requires an HTTP BOX_URL on 127.0.0.1");
            return None;
        };
        if !path.is_absolute() {
            eprintln!("box sidecar requires an absolute executable path");
            return None;
        }
        let (stop, cancellation) = mpsc::channel();
        let worker = thread::spawn(move || {
            let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
            let listening =
                || TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_ok();
            if listening() {
                eprintln!("box sidecar port is already in use");
                return;
            }

            let mut command = Command::new(path);
            command.env_clear();
            for name in ["PATH", "SystemRoot", "HOME", "USERPROFILE", "TEMP", "TMP", "TMPDIR", "YAATAL_MODELS", "BRAIN_URL", "BRAIN_ROUTES"] {
                if let Some(value) = std::env::var_os(name) {
                    command.env(name, value);
                }
            }
            // yaatal-box reads its bind and key from env (server/yaatal_box.cpp: YAATAL_HOST, YAATAL_PORT, YAATAL_API_KEY).
            if let Some(key) = std::env::var_os("BOX_API_KEY") {
                command.env("YAATAL_API_KEY", key);
            }
            command
                .env("YAATAL_HOST", "127.0.0.1")
                .env("YAATAL_PORT", port.to_string())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let Ok(child) = command.spawn() else {
                eprintln!("box sidecar could not start");
                return;
            };
            let mut child = OwnedChild(child);
            #[cfg(windows)]
            let Some(_job) = windows_job::Job::bind(&child.0) else {
                eprintln!("box sidecar could not be attached to the Windows job");
                return;
            };
            let deadline = Instant::now() + Duration::from_secs(15);
            let mut ready = false;
            while let Err(RecvTimeoutError::Timeout) =
                cancellation.recv_timeout(Duration::from_millis(200))
            {
                match child.0.try_wait() {
                    Ok(None) => {}
                    _ => {
                        eprintln!("box sidecar exited");
                        return;
                    }
                }
                if !ready {
                    ready = listening();
                    if !ready && Instant::now() >= deadline {
                        eprintln!("box sidecar did not start listening");
                        return;
                    }
                }
            }
        });
        Some(Self { stop, worker: Some(worker) })
    }
}

impl Drop for Sidecar {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

struct OwnedChild(Child);

impl Drop for OwnedChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn sidecar_port(url: &Url) -> Option<u16> {
    let port = url.port_or_known_default()?;
    (url.scheme() == "http" && url.host_str() == Some("127.0.0.1") && port != 0).then_some(port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidecar_only_binds_the_ipv4_loopback_box_origin() {
        for (raw, expected) in [
            ("http://127.0.0.1:8000", Some(8000)),
            ("http://127.0.0.1:0", None),
            ("http://localhost:8000", None),
            ("http://[::1]:8000", None),
            ("http://0.0.0.0:8000", None),
            ("https://127.0.0.1:8000", None),
        ] {
            assert_eq!(sidecar_port(&Url::parse(raw).unwrap()), expected);
        }
    }
}

// Keep the Windows child and any descendants tied to the shell process, as
// the Studio supervisor does. The worker owns and closes the job handle.
#[cfg(windows)]
mod windows_job {
    use std::{ffi::c_void, mem::size_of_val, os::windows::io::AsRawHandle, process::Child, ptr::null};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        },
    };

    pub struct Job(HANDLE);

    impl Job {
        pub fn bind(child: &Child) -> Option<Self> {
            // The unnamed job has a private, non-inheritable handle. The
            // information struct is a Win32 POD structure with zero defaults.
            unsafe {
                let handle = CreateJobObjectW(null(), null());
                if handle.is_null() {
                    return None;
                }
                let job = Self(handle);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                if SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                    size_of_val(&info) as u32,
                ) == 0 || AssignProcessToJobObject(handle, child.as_raw_handle()) == 0 {
                    return None;
                }
                Some(job)
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // The handle was returned by CreateJobObjectW and is owned here.
            unsafe { CloseHandle(self.0) };
        }
    }
}
