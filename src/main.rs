#![allow(unused_imports, unused_variables, dead_code)]
use std::{
	env,
	fs,
	io,
	os::unix::fs::symlink,
	path::Path,
	time::{ SystemTime, UNIX_EPOCH },
	ffi::OsString,
	error::Error,
	
	
};

mod workspace;
mod overlay;

struct Command<'a> {
    command: String,
    files: Vec<&'a str>,
}

struct Blob {
    id: u64,
}

fn main() -> std::io::Result<()> {
    // parsing command line arguemnts
    let mut iter = env::args_os().skip(1);
	
	let workspaces: Vec<workspace::Workspace> = Vec::new();
	
    while let Some(arg) = iter.next()
    {
		// NOTE: every command can get a target directory as a param
        match arg.to_str().unwrap_or_default()
		{
			"list"     => { workspace::list_all_mount_points()?; }
            "stage"    =>
			{
				let mut files: Vec<OsString> = Vec::new();
				while let Some(file) = iter.next() {
					files.push(file);
				}
				
				for file in &files {
					
					let path = Path::new(file);
					if path.is_file() {}
					else if path.is_dir() {}
					
					
				}
			}
            "clone"    => {
				workspace::fir_pull_http();
				workspace::fir_pull_ssh();
			}
            "init"     =>
			{
                let (Some(source), None) = (iter.next(), iter.next()) else {
                    return Err(io::Error::new( io::ErrorKind::InvalidInput, "usage: fir init <source-dir>"));
                };
				
                let source = fs::canonicalize(source)?;
                if !source.metadata()?.is_dir() {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "source must be a directory"));
                }
				
                let config = Path::new(".fir");
                fs::create_dir(config)?;
                if let Err(error) = symlink(&source, config.join("source")) {
                    let _ = fs::remove_dir(config);
                    return Err(error);
                }
				
				// TODO: we have to record the current state of the code. and make that out ro buffer
				// ?? does it rework to just remount the source code as read only within this directory?
				// how do we define what is source code and what is something else?
				
				
				let _ = fs::create_dir(".fir/base");
				let _ = fs::create_dir(".fir/upper");
				let _ = fs::create_dir(".fir/lower");
				
				
				let _ = workspace::mount_current_directory_as_read_only(".", ".fir/base");
				
				
			}
            "diffit"     =>
			{
				// 1. diff the workspace code with the read only base
				let _ = fs::create_dir_all(".fir/patches")?;
			}
            "branch "  =>
			{
				
				
			}
            "pull"     =>
			{
				
				
			}
            "push"     =>
			{
				// this could maybe the call to initiate the "garbage" collector that cleanes up workspaces
				
				
			}
            "new-workspace" =>
			{
				//- check difference after mounting
				{
					let path = "/proc/self/ns/mnt";
					let before = std::fs::read_link(path)?;
					let after  = std::fs::read_link(path)?;
				}
				
				
				let now = SystemTime::now();
				let time_based_id = now.duration_since(UNIX_EPOCH).expect("error").as_secs();
				
				println!("id: {:?}", time_based_id);
				let workspace_path = format!(".fir/workspaces/{}", time_based_id);
				let _ = fs::create_dir_all(workspace_path);
            }
			"mount" => {
				
				// attach to a workspace
                workspace::unshare_mount_namespace()?;
				
                let (Some(source), None) = (iter.next(), iter.next()) else {
                    return Err(io::Error::new( io::ErrorKind::InvalidInput, "usage: fir mount <source-dir> <target-dir>"));
                };
				
				let name = match source.into_string() {
					
					Ok(name) => name,
					Err(_)   => return Err(io::Error::new(io::ErrorKind::InvalidInput,"filename is not valid UTF-8"))
						
				};
				
                workspace::mount_current_directory_as_read_only(&name, "")?;
				
			}
            _ => {}
        }
    }
	
    Ok(())
}

// - version control

fn generate_file_hash(file: &str) -> Blob {
    todo!()
}

fn generate_diff<'a>(source: &'a str, changes: &'a str, local_copy: &'a str) -> &'a str {
    todo!()
}
