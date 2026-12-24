use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use serde_json::{Value, json};
use std::time::{Duration, Instant};
fn rate(n: u64, ns: u64) -> Result<f64> {
    ensure!(n > 0 && ns != 0, "no generation time");
    Ok(n as f64 * 1e9 / ns as f64)
}
fn completion(v: &Value) -> Result<&'static str> {
    ensure!(
        v["error"].is_null() && v["done"] == true,
        "generation failed or incomplete"
    );
    ensure!(v["response"].is_string(), "missing generated response");
    Ok(if v["done_reason"] == "length" {
        "   [output truncated]"
    } else {
        ""
    })
}
fn run(a: &[String]) -> Result<()> {
    if a[0] == "list" && a.len() == 1 {
        let r: Value = ureq::get("http://127.0.0.1:11434/api/tags")
            .timeout(Duration::from_secs(10))
            .call()?
            .into_json()?;
        for m in r["models"]
            .as_array()
            .ok_or(anyhow::anyhow!("invalid inventory"))?
        {
            println!(
                "{:<32} {:>7.2} GiB   {}",
                m["name"].as_str().unwrap_or("?"),
                m["size"].as_f64().unwrap_or_default() / 1073741824.,
                m["details"]["quantization_level"]
            )
        }
        return Ok(());
    }
    ensure!(a.len() == 4 && a[0] == "bench", "see --help");
    let n: usize = a[2].parse()?;
    ensure!((1..=20).contains(&n), "choose 1–20 runs");
    let mut speeds = Vec::new();
    for i in 1..=n {
        let t = Instant::now();
        let v:Value=ureq::post("http://127.0.0.1:11434/api/generate").timeout(Duration::from_secs(180)).send_json(json!({"model":a[1],"prompt":a[3],"stream":false,"options":{"num_predict":128,"temperature":0}}))?.into_json()?;
        let status = completion(&v)?;
        let field = |k: &str| v[k].as_u64().ok_or(anyhow::anyhow!("missing {k}"));
        let speed = rate(field("eval_count")?, field("eval_duration")?)?;
        speeds.push(speed);
        println!(
            " {i:02}   {speed:.1} tok/s   {} ms load   {} ms total{status}",
            field("load_duration")? / 1000000,
            t.elapsed().as_millis()
        );
        if i == 1 {
            println!("{}", v["response"])
        }
    }
    speeds.sort_by(f64::total_cmp);
    println!(
        "Median   {:.1} tok/s",
        (speeds[(n - 1) / 2] + speeds[n / 2]) / 2.
    );
    Ok(())
}
#[test]
fn throughput() {
    assert_eq!(rate(5, 500000000).unwrap(), 10.);
    assert!(rate(1, 0).is_err())
}

#[test]
fn missing_tokens() {
    assert!(rate(0, 10).is_err());
}

#[test]
fn separates_capped_from_incomplete_runs() {
    let mut v = json!({"done":true,"response":"ok","done_reason":"stop"});
    assert_eq!(completion(&v).unwrap(), "");
    v["done_reason"] = json!("length");
    assert!(completion(&v).unwrap().contains("truncated"));
    v["done"] = json!(false);
    assert!(completion(&v).is_err());
    assert!(completion(&json!({"done":true})).is_err());
    assert!(completion(&json!({"done":true,"response":"","error":"failed"})).is_err());
}
