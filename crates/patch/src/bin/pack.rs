//! pack <folder ng release> <labas, walang extension> <bersyon> [BAGO.txt]
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [dir, out, version, rest @ ..] = &a[..] else { panic!("pack <folder> <labas> <bersyon> [BAGO.txt]") };
    // mga linya sa ilalim ng "## <bersyon>" hanggang sa susunod na "##"
    let text = rest.first().map_or(String::new(), |p| std::fs::read_to_string(p).expect("BAGO.txt"));
    let notes = text.lines().skip_while(|l| l.trim() != format!("## {}", version.trim_start_matches('v'))).skip(1).take_while(|l| !l.starts_with("##")).map(|l| l.trim().trim_start_matches("- ").to_string()).filter(|l| !l.is_empty()).collect();
    let (raw, len) = patch::pack::pack(dir.as_ref(), out.as_ref(), version, notes).expect("pack");
    println!("{out}.pak: {} mula sa {}", patch::mb(len), patch::mb(raw));
}
