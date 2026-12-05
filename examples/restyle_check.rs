fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = vi_translator_core::memory::Memory::load(std::path::PathBuf::from(&a[1]), "ar");
    for l in &a[2..] {
        println!("{l} => {:?}", m.restyled(l, &[], &[]).map(|s| s.into_iter().map(|x| x.0).collect::<String>()));
    }
}
