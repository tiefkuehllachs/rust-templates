// Derives the 16-byte VST3 class id from the project name, so every plugin gets its own id
// and the same name always gives the same id. Two 32-bit FNV-1a hashes with different seeds,
// written as 16 hex characters (one ASCII byte each).

fn fnv1a(text, seed) {
    let hash = seed;
    for c in text {
        hash = ((hash ^ c.to_int()) * 16777619) & 0xFFFFFFFF;
    }
    let hex = to_hex(hash);
    while hex.len() < 8 {
        hex = "0" + hex;
    }
    hex
}

let name = variable::get("project-name");
variable::set("vst3_id", fnv1a(name, 2166136261) + fnv1a(name, 84696351));
