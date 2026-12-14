use std::io::{Write, Read};
use std::env;
use std::fs;
use sha1::{Sha1, Digest};
use flate2::{write::ZlibEncoder, Compression, read::ZlibDecoder};


fn init() -> std::io::Result<()>{
    fs::create_dir_all(".minigit/objects/")?;
    fs::create_dir_all(".minigit/refs/heads/")?;
    fs::write(".minigit/HEAD", "ref: refs/heads/main\n")?;
    println!("Initializing repository...");
    Ok(())
}


fn store_blob(path: &str) -> std::io::Result<String> {
    let contents = fs::read(path)?;

    let mut hasher = Sha1::new();

    let header = format!("blob {}\0", contents.len());

    hasher.update(header.as_bytes());
    hasher.update(&contents);

    let hash = hasher.finalize();
    let hex_hash = hex::encode(hash);

    let dir = format!(".minigit/objects/{}", &hex_hash[0..2]);
    fs::create_dir_all(&dir)?;

    let object_name = &hex_hash[2..];
    let object_path = format!("{}/{}",&dir, &object_name);

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&header.as_bytes())?;
    encoder.write_all(&contents)?;
    let compressed = encoder.finish()?;
    fs::write(object_path,compressed)?;
    Ok(hex_hash)
}


fn hash_object(path: Option<&str>) -> std::io::Result<()>{
    match path {
    Some(path) => {
        let blob = store_blob(path)?;
        println!("{blob}")
    }

    None => println!("Object to be hashed not provided...")
    }
    Ok(())
}


fn cat_file(hash: Option<&str>) -> std::io::Result<()>{
    match hash {
        Some(hash) => {
            if (hash.len() != 40) || (!hash.bytes().all(|byte| byte.is_ascii_hexdigit())) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput, 
                    "Hash must be 40 hexadecimal characters",
                ));
            };

            let path = format!(".minigit/objects/{}/{}", &hash[..2], &hash[2..]);
            let file = fs::File::open(path)?;
            let mut z = ZlibDecoder::new(file);

            let mut decoded = Vec::new();
            z.read_to_end(&mut decoded)?;

            let Some(separator) = decoded.iter().position(|&b| b == 0)
                else {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "missing header terminator",
                    ));
                };

            let header = &decoded[.. separator];
            let contents = &decoded[separator +1 ..];
            let expected = format!("blob {}", contents.len());

            if header != expected.as_bytes() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Invalid blob header because of wrong type or size",
                ));
            };

            std::io::stdout().write_all(contents)?;
        }

        None => println!("Object to be decoded not provided...")
    }
    Ok(())
}


fn add(path: Option<&str>) -> std::io::Result<()>{
    match path {
        Some(path) => {
            let hash = store_blob(path)?;

            let mut index = fs::OpenOptions::new()
                                    .create(true)
                                    .append(true)
                                    .open(".minigit/index")?;

            writeln!(index, "{hash}\t{path}")?;
            println!("Adding files...");
        },

        None => {println!("File to be added is missing...")},
    }

    Ok(())
}


fn main() -> std::io::Result<()>{
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("init") => {
            init()?;
        }
        Some("hash-object") => {
            let path = args.get(2).map(String::as_str);
            hash_object(path)?;
        }
        Some("cat-file") => {
            let hash = args.get(2).map(String::as_str);
            cat_file(hash)?;
        }

        Some("add") => {
            let path = args.get(2).map(String::as_str);
            add(path)?;
        }

        Some("commit") => println!("Creating commit..."),
        Some(_) => println!("Unknown command"),
        None => println!("No command provided")
    }
    Ok(())
}