use std::{
    ffi::{CString, c_char, c_int, c_ulong, c_void},
    io,
    os::unix::ffi::OsStrExt,
    path::Path,
    ptr,
};

pub(crate) struct Workspace<'a> {
    name: &'a str,
	path: &'a str,
    id: u64,
}

// sources: the flags can be found here
// https://github.com/torvalds/linux/blob/master/include/uapi/linux/mount.h

#[link(name = "c")]
unsafe extern "C" {
    fn unshare(flags: c_int) -> c_int;
	fn mount(source: *const c_char, target: *const c_char, filesystemtype: *const c_char, mountflags: c_ulong, data: *const c_void) -> c_int;
	fn umount(target: *const c_char) -> c_int;
	
}

pub(crate) fn list_all_mount_points() -> io::Result<()> {
	let path     = "/proc/self/mountinfo";
	let contents = std::fs::read_to_string(path)?;
	// print!("{contents}");
	Ok(())
}

// CLONE_NEWNS flag :: creating namespaces
// https://man7.org/linux/man-pages/man2/unshare.2.html
pub(crate) fn unshare_mount_namespace() -> io::Result<()>
{
    const CLONE_NEWNS: c_int = 0x0002_0000;
    const CLONE_NEWUSER: c_int = 0x1000_0000;
	
    if unsafe { unshare(CLONE_NEWNS | CLONE_NEWUSER) } == -1
	{
        Err(io::Error::last_os_error())
    }
	else
	{
        Ok(())
    }
}

pub(crate) fn fir_pull_http()
{
	const MS_RDONLY:  c_ulong = 0x0000_0001;
	
	todo!();
	// 1.  pull the remote using http
	// 2.  mount the directory as MS_RDONLY
	
}

pub(crate) fn fir_pull_ssh()
{
	// 1.  pull the remote using http
	// 2.  mount the directory as MS_RDONLY
	todo!();
}

pub(crate) fn mount_current_directory_as_read_only(_source: &str, _target: &str) -> io::Result<()>
{
    const MS_REMOUNT: c_ulong   = 0x0000_0020;
    const MS_RDONLY:  c_ulong   = 0x0000_0001;
	
    let source = CString::new(_source.as_bytes())?;
    let target = CString::new(_target.as_bytes())?;
	
	
	let result = unsafe {
		mount(source.as_ptr(), source.as_ptr(), ptr::null(), MS_RDONLY | MS_RDONLY, ptr::null())
	};
	
	if result == -1 {
		return Err(io::Error::last_os_error());
	}
	Ok(())
}

pub(crate) fn create_read_only_base_for_workspace(source: &Path, target: &Path) -> io::Result<()> {
	
    const MS_RDONLY:  c_ulong   = 0x0000_0001;
    const MS_NOSUID:  c_ulong   = 0x0000_0002;
    const MS_NODEV:   c_ulong   = 0x0000_0004;
    const MS_REMOUNT: c_ulong   = 0x0000_0020;
    const MS_BIND:    c_ulong   = 0x0000_1000;
	
    let source = CString::new(source.as_os_str().as_bytes())?;
    let target = CString::new(target.as_os_str().as_bytes())?;
	
    let result = unsafe {
        mount(source.as_ptr(), target.as_ptr(), ptr::null(), MS_BIND, ptr::null())
    };
	
    if result == -1 {
        return Err(io::Error::last_os_error());
    }
	
    let result = unsafe { mount(ptr::null(), target.as_ptr(), ptr::null(), MS_REMOUNT | MS_BIND  | MS_NOSUID | MS_NODEV, ptr::null()) };
	
    if result == -1 {
        let error = io::Error::last_os_error();
        if unsafe { umount(target.as_ptr()) } == -1 {
            let cleanup_error = io::Error::last_os_error();
            return Err(io::Error::new( error.kind(), format!("read-only remount failed ({error}), and unmount failed ({cleanup_error})"), ));
        }
        return Err(error);
    }
	
    Ok(())
}

