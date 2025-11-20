//TODO: USE FILE SIGNATURES
use std::{
    cmp, env,
    fs::{exists, metadata, read_dir},
};

struct Entry {
    name: String,
    is_dir: bool,
    size: String,
    ext: String,
}

fn main() {
    let mut path: String = String::from("./");
    let mut args: Vec<String> = env::args().collect();
    let mut files: Vec<Entry> = vec![];
    if args.len() > 1 {
        args.remove(0);
        path = args.join(" ").to_string();
    }
    let exsistence = exists(&path);
    if exsistence.is_err() {
        eprintln!("Error:{}", exsistence.unwrap_err());
    } else {
        if exsistence.unwrap() {
            let metadata = metadata(&path);
            if metadata.is_err() {
                eprintln!("Error: {}", metadata.unwrap_err());
            } else {
                if metadata.unwrap().is_dir() {
                    // let mut json_str: String = String::from("[");
                    let dir_obj = read_dir(&path);
                    if dir_obj.is_err() {
                        eprintln!("Error: {}", dir_obj.unwrap_err());
                    } else {
                        for entry in dir_obj.unwrap() {
                            if entry.is_err() {
                                eprintln!("Error: {}", entry.unwrap_err());
                            } else {
                                let unwrapped_entry = entry.unwrap();
                                let metadata_entry = unwrapped_entry.metadata().unwrap();
                                if metadata_entry.is_dir() {
                                    files.push(Entry {
                                        name: unwrapped_entry.file_name().into_string().unwrap(),
                                        is_dir: true,
                                        size: "".to_string(),
                                        ext: "".to_string(),
                                    });
                                    // json_str.push_str(&format!(
                                    //     "{{\"name\":{:?},\"isDir\":true}},",
                                    //     unwrapped_entry.file_name()
                                    // ));
                                    //.rsplit_once(".")
                                    // .unwrap_or((
                                    //     unwrapped_entry.file_name().to_str().unwrap(),
                                    //     "",
                                    // ))
                                    // .0
                                } else {
                                    files.push(Entry {
                                        name: unwrapped_entry
                                            .file_name()
                                            .into_string()
                                            .unwrap_or_default()
                                            .to_string(),
                                        is_dir: false,
                                        size: convert_bytes_to_string(metadata_entry.len()),
                                        ext: unwrapped_entry
                                            .file_name()
                                            .into_string()
                                            .unwrap_or_default()
                                            .rsplit_once(".")
                                            .unwrap_or_default()
                                            .1
                                            .to_string(),
                                    });
                                    // json_str.push_str(
                                    //     &format!("{{\"name\":{:?},\"isDir\":false,\"size\":{:?},\"type\":{:?}}},",
                                    //     unwrapped_entry.file_name(),
                                    //     convertBytestoString(metadata_entry.len()),
                                    //     unwrapped_entry.file_name().into_string().unwrap_or_default().rsplit_once(".").unwrap_or_default().1)
                                    // );
                                }
                            }
                        }
                        // json_str.pop();
                        // json_str.push(']');
                        sort_the_files(&mut files);
                    }
                } else {
                    print!("[]");
                }
            }
        } else {
            print!("NoPath");
        }
    }
}

fn convert_bytes_to_string(size: u64) -> String {
    if size == 0 {
        return "0B".to_string();
    }

    let units = ["B", "KB", "MB", "GB", "TB", "PB", "EB"];
    let size_f64 = size as f64;

    let index = (size_f64.log2() / 10.0).floor() as usize;
    let index = index.min(units.len() - 1);

    let value = size_f64 / 1024.0_f64.powi(index as i32);

    format!("{:.2}{}", value, units[index])
}

// fn detectFileSignature() -> String{
//     return String::new();
// }

fn sort_the_files(files_data: &mut Vec<Entry>) {
    files_data.sort_by(|a, b| {
        if a.is_dir && !b.is_dir {
            return cmp::Ordering::Less;
        };
        if b.is_dir && !a.is_dir {
            return cmp::Ordering::Greater;
        };
        return a.name.cmp(&b.name);
    });
    let mut json_str: String = String::from("[");
    for entry in files_data {
        json_str.push_str(&format!(
            "{{\"name\":{:?},\"isDir\":{:?},\"size\":{:?},\"type\":{:?}}},",
            &entry.name, &entry.is_dir, &entry.size, &entry.ext
        ));
    }
    json_str.pop();
    json_str.push(']');
    print!("{json_str}");
}
