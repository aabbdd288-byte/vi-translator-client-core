//! dump <data dir> <out.jsonl>: the ready pack kept there, as JSON lines {"en","ar"}.
//! write <data dir> <in.jsonl>: each {"en","ar"} kept as that line's rewrite (restyled-ar.dat).
use vi_translator_core::{memory, sync};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&a[2]);
    match a[1].as_str() {
        "dump" => {
            let pack = sync::kept_pack_in(&dir, "gta6", "ar").expect("no pack there");
            let out: String = pack.iter().map(|e| serde_json::json!({"en": e.en, "ar": e.ar}).to_string() + "\n").collect();
            std::fs::write(&a[3], out).unwrap();
            eprintln!("{} lines", pack.len());
        }
        "write" => {
            let mut m = memory::Memory::load(dir.clone(), "ar");
            let mut n = 0;
            for l in std::fs::read_to_string(&a[3]).unwrap().lines() {
                let v: serde_json::Value = serde_json::from_str(l).unwrap();
                let (en, ar) = (v["en"].as_str().unwrap(), v["ar"].as_str().unwrap());
                if !ar.trim().is_empty() {
                    m.put_restyled_template(en, ar);
                    n += 1;
                }
            }
            eprintln!("{n} lines kept");
        }
        _ => panic!("dump | write"),
    }
}
