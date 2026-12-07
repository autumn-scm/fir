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
mod diff;

// the staged files have the life time of the complete state.
// because fir is a stateless machine but saves a state per directory
// we read and write this complete state with every call
struct State<'a> {
	read_only_section_is_monuted: bool,
	staged_files: Vec<&'a str>,
	workspaces: Vec<workspace::Workspace<'a>>,
}

fn main() -> io::Result<()> {
    // parsing command line arguemnts
    let mut iter = env::args_os().skip(1);
	
    while let Some(arg) = iter.next()
    {
		// NOTE: every command can get a target directory as a param
        match arg.to_str().unwrap_or_default()
		{
			"list"     => { workspace::list_all_mount_points()?; }
            "stage"    =>
			{
				let mut files: Vec<OsString> = Vec::new();
				while let Some(file) = iter.next()
				{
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
				
				// fs::canonicalize resolves symbolic links and resolves the path etc.
                let source = fs::canonicalize(source)?;
                if !source.metadata()?.is_dir() {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "source must be a directory"));
                }
				
                let config = Path::new(".fir");
				fs::create_dir_all(config)?;
				let base_dir = config.join("base");
				fs::create_dir_all(&base_dir)?; // read only base
				let _ = workspace::mount_read_only(&base_dir, &base_dir);
				
			}
            "diffit"     =>
			{
				// 1. diff the workspace code with the read only base
				let _ = fs::create_dir_all(".fir/patches")?;
				diff::get_file_diff();
			}
            "branch "  =>
			{
				
				// TODO: add the possible actions
                let (Some(branch), None) = (iter.next(), iter.next()) else {
                    return Err(io::Error::new( io::ErrorKind::InvalidInput, "usage: fir branch <action> <branch-name>"));
                };
				
				
				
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
				let now = SystemTime::now();
				let time_based_id = now.duration_since(UNIX_EPOCH).expect("error").as_secs();
				let workspace_dir = Path::new(".fir/workspaces").join(time_based_id.to_string());
				fs::create_dir_all(&workspace_dir)?;
				
				for name in ["changes", "work", "project"]
				{
					fs::create_dir_all(workspace_dir.join(name))?;
				}
            }
			"mount" => {
				
				fs::create_dir_all(".fir/base")?;
				fs::create_dir_all(".fir/upper")?;
				fs::create_dir_all(".fir/lower")?;
				
				workspace::mount_read_only(Path::new("."), Path::new(".fir/base"))?;
				overlay::mount_overlay()?;
				
				// attach to a workspace
                workspace::unshare_mount_namespace()?;
				
                let (Some(source), None) = (iter.next(), iter.next()) else {
                    return Err(io::Error::new( io::ErrorKind::InvalidInput, "usage: fir mount <source-dir> <target-dir>"));
                };
				
				let name = match source.into_string() {
					
					Ok(name) => name,
					Err(_)   => return Err(io::Error::new(io::ErrorKind::InvalidInput,"filename is not valid UTF-8"))
						
				};
				
                workspace::mount_read_only(Path::new(&name), Path::new(""))?;
				overlay::mount_overlay()?;
			}
            _ => {}
        }
    }
	
    Ok(())
}
