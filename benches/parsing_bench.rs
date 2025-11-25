// Parsing benchmarks
// Run with: cargo bench

use codegraph::parser::Parser;
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn parse_benchmark(c: &mut Criterion) {
    let source = r#"
        package com.example;

        public class Test {
            public void hello() {
                System.out.println("Hello");
            }
        }
    "#;

    c.bench_function("parse simple class", |b| {
        b.iter(|| {
            let mut parser = Parser::new().unwrap();
            parser.parse_string(black_box(source))
        })
    });
}

criterion_group!(benches, parse_benchmark);
criterion_main!(benches);
