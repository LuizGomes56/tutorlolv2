use math::{calculator::calculator, realtime::RealtimeBuilder};
use std::{hint::black_box, time::Instant};
fn time(mut f: impl FnMut()) -> f64 {
    for _ in 0..20_000 { f(); }
    let mut best = f64::MAX;
    for _ in 0..30 {
        let s = Instant::now();
        for _ in 0..20_000 { f(); }
        best = best.min(s.elapsed().as_nanos() as f64 / 20_000.0);
    }
    best
}
fn main() {
    let w = perf::generate(42, 32, 5, perf::StatsMode::Inferred).unwrap();
    for monsters in [true, false] {
        let games = w.games.iter().map(|g| g.clone().with_monsters(monsters)).collect::<Vec<_>>();
        let p = games.iter().map(|g| g.prepare()).collect::<Vec<_>>();
        let mut i = 0;
        let t = time(|| { drop(black_box(calculator(black_box(p[i % 32].as_input())))); i += 1; });
        let b = p.iter().map(|g| serde_json::to_vec(&calculator(g.as_input())).unwrap().len()).sum::<usize>() / 32;
        println!("calculator monsters={monsters}: {t:.0} ns, {b} bytes");
    }
    let text = std::fs::read("crates/perf/fixtures/realtime-n5-a4-g32-s42.json").unwrap();
    let w: perf::realtime::RealtimeWorkload = serde_json::from_slice(&text).unwrap();
    for purchases in [true, false] {
        let mut i = 0;
        let t = time(|| { drop(black_box(RealtimeBuilder::new(black_box(&w.games[i % 32])).with_purchases(purchases).eval())); i += 1; });
        let b = w.games.iter().map(|g| serde_json::to_vec(&RealtimeBuilder::new(g).with_purchases(purchases).eval().unwrap()).unwrap().len()).sum::<usize>() / 32;
        println!("realtime purchases={purchases}: {t:.0} ns, {b} bytes");
    }
}
