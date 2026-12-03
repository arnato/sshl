use std::fs;
use std::path::Path;

// Garantisce che `web/dist` esista, così `cargo build`/`cargo test` funzionano
// anche senza aver compilato il frontend (serve solo per `sshl --web`).
fn main() {
    println!("cargo:rerun-if-changed=web/dist");
    let dist = Path::new("web/dist");
    if !dist.join("index.html").exists() {
        fs::create_dir_all(dist).expect("impossibile creare web/dist");
        fs::write(
            dist.join("index.html"),
            "<!doctype html><meta charset=utf-8><title>sshl</title>\
             <p>Frontend non compilato: esegui <code>npm ci &amp;&amp; npm run build</code> in <code>web/</code> e ricompila.</p>",
        )
        .expect("impossibile scrivere il placeholder");
    }
}
