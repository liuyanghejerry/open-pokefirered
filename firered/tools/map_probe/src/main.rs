fn main() {
    let args: Vec<String> = std::env::args().collect();
    let name = args.get(1).map(|s| s.as_str()).unwrap_or("PalletTown_PlayersHouse_2F");
    let m = firered_data::maps::GameMap::load(name).expect("load map");
    println!("{}: {}x{}", name, m.map_width(), m.map_height());
    for y in 0..m.map_height() as i32 {
        let mut row = String::new();
        for x in 0..m.map_width() as i32 {
            if m.is_blocked(x, y) { row.push('#'); } else { row.push('.'); }
        }
        println!("{:2} {}", y, row);
    }
    let ev: serde_json::Value =
        serde_json::from_str(m.events_json()).expect("events");
    println!("warps: {}", serde_json::to_string(&ev["warps"]).unwrap());
}
