use sizexone_scan::{scan, Progress};
use std::sync::atomic::Ordering::Relaxed;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [cmd, path, rest @ ..] = args.as_slice() else { usage() };
    if cmd != "scan" {
        usage()
    }
    let (progress, start) = (Progress::default(), std::time::Instant::now());
    let tree = match scan(path.as_ref(), &progress) {
        Ok(Some(t)) => t,
        Ok(None) => unreachable!("nothing cancels a CLI scan"),
        Err(e) => {
            eprintln!("Cannot scan {path}: {e}");
            std::process::exit(1)
        }
    };
    let top: Vec<_> = tree.children_by_size(0).into_iter().take(15).map(|i| tree.item(i)).collect();
    if rest.iter().any(|a| a == "--json") {
        let out = serde_json::json!({
            "root": tree.root_path, "sizeOnDisk": tree.size(0), "size": tree.logical(0), "files": tree.files(0),
            "unreadable": progress.denied.load(Relaxed), "seconds": start.elapsed().as_secs_f64(), "top": top,
        });
        println!("{out:#}");
    } else {
        for i in top {
            println!("{:>12.1} MB  {}", i.size as f64 / 1048576.0, i.name);
        }
        println!("{} files, {:.1} MB on disk, {:.2?}", tree.files(0), tree.size(0) as f64 / 1048576.0, start.elapsed());
    }
}

fn usage() -> ! {
    eprintln!("Usage: sizexone-cli scan <folder> [--json]");
    std::process::exit(2)
}
