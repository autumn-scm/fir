use std::{io};

use crate::workspace::mount;

pub(crate) fn mount_overlay() -> io::Result<()>
{
	// userxattr: extends the attributes from the user
	let options = c"lowerdir=base,upperdir=patches,workdir=work,userxattr";
	
	let result = unsafe {
		mount(c"overlay".as_ptr(), c"project".as_ptr(), c"overlay".as_ptr(), 0, options.as_ptr().cast())
	};
	
	if result == -1 {
		return Err(io::Error::last_os_error());
	}
	
	Ok(())
}
