// flux-core v0.1.0
// Rust tabanlı task runner - Shell versiyonunun evrimi

use std::collections::HashMap;
use std::env;
use std::process::{Command, exit};
use std::fs;

#[derive(Debug)]
struct Task {
    name: String,
    command: String,
    description: String,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    println!("🚀 Flux v0.1.0 - Task Runner (Rust Core)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    if args.len() < 2 || args[1] == "help" || args[1] == "--help" || args[1] == "-h" {
        show_help();
        exit(0);
    }
    
    let task_name = &args[1];
    let task_args: Vec<String> = args.iter().skip(2).cloned().collect();
    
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
            exit(1);
        }
    }
}

fn show_help() {
    println!("Kullanım: flux <task> [args...]");
    println!("");
    println!("Örnekler:");
    println!("  flux build");
    println!("  flux test");
    println!("  flux run --release");
    println!("");
    println!("Config: flux.yaml");
}

fn load_config(path: &str) -> Result<HashMap<String, Task>, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let mut tasks = HashMap::new();
    
    // Basit YAML parsing (v0.1.0 için yeterli)
    let mut current_task: Option<String> = None;
    let mut current_command = String::new();
    let mut current_description = String::new();
    
    for line in content.lines() {
        let trimmed = line.trim();
        
        if trimmed.ends_with(':') && !trimmed.starts_with(' ') && !trimmed.starts_with('\t') {
            // Önceki task'i kaydet
            if let Some(name) = current_task.take() {
                tasks.insert(name.clone(), Task {
                    name,
                    command: current_command.trim().to_string(),
                    description: current_description.trim().to_string(),
                });
            }
            
            // Yeni task başlat
            current_task = Some(trimmed.trim_end_matches(':').to_string());
            current_command.clear();
            current_description.clear();
        } else if let Some(ref _name) = current_task {
            if trimmed.starts_with("command:") {
                current_command = trimmed
                    .splitn(2, ':')
                    .nth(1)
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string();
            } else if trimmed.starts_with("description:") {
                current_description = trimmed
                    .splitn(2, ':')
                    .nth(1)
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string();
            }
        }
    }
    
    // Son task'i kaydet
    if let Some(name) = current_task {
        tasks.insert(name.clone(), Task {
            name,
            command: current_command.trim().to_string(),
            description: current_description.trim().to_string(),
        });
    }
    
    Ok(tasks)
}

fn run_task(task: &Task, args: &[String]) {
    println!("📝 Task: {}", task.name);
    println!("📖 Açıklama: {}", task.description);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    // Command + args birleştir
    let full_command = if args.is_empty() {
        task.command.clone()
    } else {
        format!("{} {}", task.command, args.join(" "))
    };
    
    println!("→ Running: {}", full_command);
    
    // Shell üzerinden çalıştır
    let output = Command::new("sh")
        .arg("-c")
        .arg(&full_command)
        .status();
    
    match output {
        Ok(status) => {
            if status.success() {
                println!("");
                println!("✅ Task başarıyla tamamlandı: {}", task.name);
                exit(0);
            } else {
                println!("");
                println!("❌ Task başarısız oldu: {} (exit code: {:?})", 
                    task.name, status.code());
                exit(status.code().unwrap_or(1));
            }
        }
        Err(e) => {
            eprintln!("❌ Komut çalıştırma hatası: {}", e);
            exit(1);
        }
    }
}
