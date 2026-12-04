#![allow(unused_imports, unused_variables, dead_code)]
use std::env;
use std::fs;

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
    let mut iter = env::args().skip(1);

    while let Some(arg) = iter.next()
    {
        match arg.as_str()
	{
            "commit"   => {}
            "clone"    => {}
            "init"     => {}
            "add"      => {}
            "diff"     => {}
            "branch "  => {}
            "pull"     => {}
            "push"     => {}
            "new-workspace" => {
                let path = "/proc/self/ns/mnt";
                let before = std::fs::read_link(path)?;
                workspace::unshare_mount_namespace()?;
                let after = std::fs::read_link(path)?;
                println!(
                    "Mount namespace: {} -> {}",
                    before.display(),
                    after.display()
                );
            }
            _ => {}
        }
    }

    // find project root
    {}

    // execting commands based on them
    // help
    Ok(())
}

fn generate_file_hash(file: &str) -> Blob {
    todo!()
}

fn generate_diff<'a>(source: &'a str, changes: &'a str, local_copy: &'a str) -> &'a str {
    todo!()
}
