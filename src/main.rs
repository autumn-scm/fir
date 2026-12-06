#![allow(unused_imports, unused_variables, dead_code)]
use std::{
	env,
	fs,
	io,
	os::unix::fs::symlink,
	path::Path,
	time::{ SystemTime, UNIX_EPOCH }
	
};

mod workspace;

struct Command<'a> {
    command: String,
    files: Vec<&'a str>,
}

struct Blob {
    id: u64,
}

struct Cache<'a> {
    blobs: Vec<&'a str>,
}


fn main() -> std::io::Result<()> {
    // parsing command line arguemnts
    let mut iter = env::args_os().skip(1);
	
    while let Some(arg) = iter.next()
    {
		// NOTE: every command can get a target directory as a param
        match arg.to_str().unwrap_or_default()
		{
			"list"     => { workspace::list_all_mount_points()?; }
            "stage"    => {}
            "clone"    => {}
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
			}
            "diff"     => {
				// 1. diff the workspace code with the read only base
				
			}
            "branch "  => {}
            "pull"     => {}
            "push"     => {}
            "new-workspace" =>
			{
                let path = "/proc/self/ns/mnt";
                let before = std::fs::read_link(path)?;
				
				let now = SystemTime::now();
				let time_based_id = now
					.duration_since(UNIX_EPOCH)
					.expect("error")
					.as_secs();
				
				println!("id: {:?}", time_based_id);
				
				let _ = fs::create_dir_all(format!(".fir/workspaces/{}", time_based_id));
				
            }
			"attach" => {
				
				// attach to a workspace
                workspace::unshare_mount_namespace()?;
				
                let (Some(source), None) = (iter.next(), iter.next()) else {
                    return Err(io::Error::new( io::ErrorKind::InvalidInput, "usage: fir init <source-dir>"));
                };
				
                workspace::mount_current_directory_as_read_only_within_the_current_namespace(
                    Path::new(&source),
                )?;
				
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
