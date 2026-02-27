use colored::*;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::Instant;
mod utils;

use utils::{to_human_size, AppArguments};

fn print_file_size(file: String, size: u64) {
    println!("{} {}", file, to_human_size(size).green());
}

struct GetSizeOptions {
    is_show: bool,
    count_of_files: Arc<Mutex<usize>>,
}

async fn get_size(
    path: String,
    size: Arc<Mutex<u64>>,
    options: GetSizeOptions,
) -> Pin<Box<dyn Future<Output = ()>>> {
    Box::pin(async move {
        let mut is_symlink: bool = false;

        match tokio::fs::symlink_metadata(&path).await {
            Ok(symlink) => {
                if symlink.is_symlink() {
                    is_symlink = true;
                };
            }
            _ => {}
        };

        if is_symlink {
            return;
        }

        let meta = tokio::fs::metadata(&path).await;

        match meta {
            Err(meta_error) => println!("{} '{}'", meta_error.to_string(), path),
            Ok(meta) => {
                if meta.is_dir() {
                    let dir_result = tokio::fs::read_dir(&path).await;

                    match dir_result {
                        Err(error) => println!("{} '{}'", error.to_string(), path),
                        Ok(mut dir) => loop {
                            let file = dir.next_entry().await.unwrap();

                            match file {
                                None => break,
                                Some(file) => {
                                    get_size(
                                        file.path().to_str().unwrap().to_string(),
                                        Arc::clone(&size),
                                        GetSizeOptions {
                                            count_of_files: Arc::clone(&options.count_of_files),
                                            is_show: options.is_show,
                                        },
                                    )
                                    .await
                                    .await;
                                }
                            }
                        },
                    }
                } else {
                    let file_size = meta.len();

                    {
                        let mut locked_size = size.lock().await;
                        *locked_size += file_size;

                        if options.is_show {
                            print_file_size(path, file_size)
                        }

                        let mut count_of_files = options.count_of_files.lock().await;
                        *count_of_files += 1;
                        
                    }
                }
            }
        }
    })
}

#[tokio::main]
async fn main() {
    let arguments: AppArguments = argh::from_env();

    let exec_time_start = match arguments.time {
        true => Some(Instant::now()),
        false => None,
    };

    let path = arguments.path;

    let count_of_files: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));

    let size = Arc::new(Mutex::new(0));

    get_size(
        path,
        Arc::clone(&size),
        GetSizeOptions {
            is_show: arguments.show,
            count_of_files: Arc::clone(&count_of_files),
        },
    )
    .await
    .await;

    let formatted_size = to_human_size(*size.lock().await).green();

    if arguments.counter {
        println!("Files: {}", count_of_files.lock().await);
    }

    if let Some(instant) = exec_time_start {
        let time = format!("{} ms", instant.elapsed().as_millis());
        println!("{} ⚡️ {}", formatted_size, time);
    } else {
        println!("{}", formatted_size);
    }
}
