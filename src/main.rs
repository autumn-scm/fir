use std::env::Args;
use std::fs;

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

fn main() -> Result<Args, String> {
    // parsing command line arguemnts
    let dir: &str = &str;
    let mut args = Args::default();
    let mut iter = env::args().skip(1);

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "commit" => {}
            "clone" => {:cd
	    }
            "init" => {}
            "add" => {}
            "diff" => {}
            "branch " => {}
            "pull" => {}
            "push" => {}
        }
    }

    // find project root
    {}

    // execting commands based on them
    // help
}

fn build_local_copy() {}

fn get_local_copy() {}

fn generate_file_hash(file: &str) -> Blob {
    let blob: Blob = Blob::new();
}

fn generate_diff(source: &str, changes: &str, local_copy: &str) -> &str {}
