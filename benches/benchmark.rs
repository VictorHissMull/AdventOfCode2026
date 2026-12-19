use advent_of_code_2026::days::{self, DAYS};
use criterion::{Criterion, criterion_group, criterion_main};

fn benchmark(c: &mut Criterion) {
    for &day in &DAYS[1..] {
        let fn_name = format!("Day {day:02}");
        let day = days::get(day).unwrap();
        c.bench_function(&format!("{fn_name} part 1"), |b| {
            b.iter(|| day.get_solution(true))
        });
        if day.get_solution(true).is_ok_and(|sol| sol.is_some()) {
            c.bench_function(&format!("{fn_name} part 2"), |b| {
                b.iter(|| day.get_solution(false))
            });
        }
    }
}

criterion_group!(benches, benchmark);
criterion_main!(benches);
