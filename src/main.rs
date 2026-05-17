// flux-core v0.2.0
// Multi-language task runner - D003 Fix

use std::collections::HashMap;
use std::env;
use std::fs;
use std::process::{exit, Command};

#[derive(Debug, Clone)]
struct Task {
    name: String,
    command: String,
    description: String,
    runner: String,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    println!("🚀 Flux v0.2.0 - Task Runner (Multi-language)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    if args.len() < 2 || args[1] == "help" || args[1] == "--help" || args[1] == "-h" {
        show_help();
        exit(0);
    }

    let task_name = &args[1];
    let task_args: Vec<String> = args.iter().skip(2).cloned().collect();

    // D003: Runner listesi için özel komut
    if task_name == "runners" {
        show_runners();
        exit(0);
    }

    // Config dosyasını oku
    let config = match load_config("flux.yaml") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ Hata: Config dosyası okunamadı: {}", e);
            exit(1);
        }
    };

    // Task'i bul
    match config.get(task_name) {
        Some(task) => {
            run_task(task, &task_args);
        }
        None => {
            eprintln!("❌ Hata: Bilinmeyen task '{}'", task_name);
            eprintln!("");
            eprintln!("Mevcut task'ler:");
            for name in config.keys() {
                println!("  • {}", name);
            }
            eprintln!("");
            eprintln!("Tüm runner'ları görmek için: flux runners");
            exit(1);
        }
    }
}

fn show_help() {
    println!("Kullanım: flux <task> [args...]");
    println!("");
    println!("Komutlar:");
    println!("  flux help       - Bu yardım mesajı");
    println!("  flux runners    - Tüm runner'ları listele (D003)");
    println!("  flux <task>     - Belirtilen task'i çalıştır");
    println!("");
    println!("Örnekler:");
    println!("  flux build              # Rust build");
    println!("  flux npm-build          # npm build");
    println!("  flux go-test -v         # Go test verbose");
    println!("");
    println!("Config: flux.yaml");
}

// D003: Runner'ları listele
fn show_runners() {
    let config = match load_config("flux.yaml") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ Config okunamadı: {}", e);
            exit(1);
        }
    };

    // Runner'lara göre grupla
    let mut runners: HashMap<String, Vec<&Task>> = HashMap::new();
    for task in config.values() {
        runners
            .entry(task.runner.clone())
            .or_default()
            .push(task);
    }

    println!("Desteklenen Runner'lar (D003):");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    for (runner, tasks) in &runners {
        println!("\n🔧 {} ({} task)", runner, tasks.len());
        for task in tasks {
            println!("   • {} - {}", task.name, task.description);
        }
    }

    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Toplam: {} runner, {} task", runners.len(), config.len());
}

fn load_config(path: &str) -> Result<HashMap<String, Task>, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let mut tasks = HashMap::new();

    let mut current_task: Option<String> = None;
    let mut current_command = String::new();
    let mut current_description = String::new();
    let mut current_runner = String::from("shell"); // default

    for line in content.lines() {
        let trimmed = line.trim();

        // Yeni task başlangıcı
        if trimmed.ends_with(':')
            && !trimmed.starts_with(' ')
            && !trimmed.starts_with('\t')
            && !trimmed.starts_with("command:")
            && !trimmed.starts_with("description:")
            && !trimmed.starts_with("runner:")
        {
            // Önceki task'i kaydet
            if let Some(name) = current_task.take() {
                tasks.insert(
                    name.clone(),
                    Task {
                        name,
                        command: current_command.trim().to_string(),
                        description: current_description.trim().to_string(),
                        runner: current_runner.clone(),
                    },
                );
            }

            // Yeni task başlat
            current_task = Some(trimmed.trim_end_matches(':').to_string());
            current_command.clear();
            current_description.clear();
            current_runner = String::from("shell"); // reset to default
        } else if let Some(ref _name) = current_task {
            if trimmed.starts_with("command:") {
                current_command = extract_value(trimmed, "command:");
            } else if trimmed.starts_with("description:") {
                current_description = extract_value(trimmed, "description:");
            } else if trimmed.starts_with("runner:") {
                // D003: runner alanını oku
                current_runner = extract_value(trimmed, "runner:");
            }
        }
    }

    // Son task'i kaydet
    if let Some(name) = current_task {
        tasks.insert(
            name.clone(),
            Task {
                name,
                command: current_command.trim().to_string(),
                description: current_description.trim().to_string(),
                runner: current_runner,
            },
        );
    }

    Ok(tasks)
}

fn extract_value(line: &str, prefix: &str) -> String {
    line.splitn(2, prefix)
        .nth(1)
        .unwrap_or("")
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string()
}

fn run_task(task: &Task, args: &[String]) {
    println!("📝 Task: {}", task.name);
    println!("🔧 Runner: {}", task.runner);
    println!("📖 Açıklama: {}", task.description);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    // Command + args birleştir
    let full_command = if args.is_empty() {
        task.command.clone()
    } else {
        format!("{} {}", task.command, args.join(" "))
    };

    println!("→ Running: {}", full_command);

    // Shell üzerinden çalıştır
    let output = Command::new("sh").arg("-c").arg(&full_command).status();

    match output {
        Ok(status) => {
            if status.success() {
                println!("");
                println!("✅ Task başarıyla tamamlandı: {}", task.name);
                exit(0);
            } else {
                println!("");
                println!(
                    "❌ Task başarısız oldu: {} (exit code: {:?})",
                    task.name,
                    status.code()
                );
                exit(status.code().unwrap_or(1));
            }
        }
        Err(e) => {
            eprintln!("❌ Komut çalıştırma hatası: {}", e);
            exit(1);
        }
    }
}
