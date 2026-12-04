use std::{ffi::c_int, io};

#[link(name = "c")]
unsafe extern "C" {
    fn unshare(flags: c_int) -> c_int;
}

// CLONE_NEWNS flag :: creating namespaces
// https://man7.org/linux/man-pages/man2/unshare.2.html#:~:text=CLONE%5FNEWNS
pub(crate) fn unshare_mount_namespace() -> io::Result<()> {
    const CLONE_NEWNS: c_int = 0x0002_0000;
    const CLONE_NEWUSER: c_int = 0x1000_0000;

    if unsafe { unshare(CLONE_NEWNS | CLONE_NEWUSER) } == -1 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
