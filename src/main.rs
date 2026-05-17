// flux-core v0.3.0
// Parallel task execution - D006 Fix

use std::collections::HashMap;
use std::env;
use std::fs;
use std::process::{Command, exit};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone)]
struct Task {
    name: String,
    command: String,
    description: String,
    runner: String,
}

#[derive(Debug)]
struct TaskResult {
    name: String,
    success: bool,
    exit_code: Option<i32>,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    println!("🚀 Flux v0.3.0 - Task Runner (Parallel Execution)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    if args.len() < 2 || args[1] == "help" || args[1] == "--help" || args[1] == "-h" {
        show_help();
        exit(0);
    }

    let task_input = &args[1];
    let task_args: Vec<String> = args.iter().skip(2).cloned().collect();

    // D006: Paralel task kontrolü (virgül ile ayrılmış)
    if task_input.contains(',') {
        let tasks: Vec<String> = task_input
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();
        run_parallel_tasks(&tasks, &task_args);
    } else {
        // Tekli task çalıştırma
        match task_input.as_str() {
            "runners" => {
                show_runners();
                exit(0);
            }
            _ => {
                let config = match load_config("flux.yaml") {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("❌ Hata: Config dosyası okunamadı: {}", e);
                        exit(1);
                    }
                };

                match config.get(task_input) {
                    Some(task) => {
                        run_single_task(task, &task_args);
                    }
                    None => {
                        eprintln!("❌ Hata: Bilinmeyen task '{}'", task_input);
                        eprintln!("");
                        eprintln!("Mevcut task'ler:");
                        for name in config.keys() {
                            println!("  • {}", name);
                        }
                        exit(1);
                    }
                }
            }
        }
    }
}

fn show_help() {
    println!("Kullanım: flux <task> [args...]");
    println!("          flux <task1,task2,...> [args...]  (D006 - Paralel)");
    println!("");
    println!("Komutlar:");
    println!("  flux help              - Bu yardım mesajı");
    println!("  flux runners           - Tüm runner'ları listele");
    println!("  flux <task>            - Tek task çalıştır");
    println!("  flux build,test        - build ve test paralel çalıştır (D006)");
    println!("");
    println!("Örnekler:");
    println!("  flux build");
    println!("  flux build --release");
    println!("  flux build,test        # Paralel");
    println!("  flux check,fmt,clippy  # 3 task paralel");
}

fn show_runners() {
    let config = match load_config("flux.yaml") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ Config okunamadı: {}", e);
            exit(1);
        }
    };

    let mut runners: HashMap<String, Vec<&Task>> = HashMap::new();
    for task in config.values() {
        runners.entry(task.runner.clone()).or_default().push(task);
    }

    println!("Desteklenen Runner'lar:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    for (runner, tasks) in &runners {
        println!("\n🔧 {} ({} task)", runner, tasks.len());
        for task in tasks {
            println!("   • {} - {}", task.name, task.description);
        }
    }

    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Toplam: {} runner, {} task", runners.len(), config.len());
}

// D006: Paralel task çalıştırma
fn run_parallel_tasks(task_names: &[String], args: &[String]) {
    let config = match load_config("flux.yaml") {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ Config okunamadı: {}", e);
            exit(1);
        }
    };

    println!("⚡ Paralel Çalıştırma (D006): {:?}", task_names);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    // Task'leri doğrula
    let mut tasks_to_run: Vec<Task> = Vec::new();
    for name in task_names {
        match config.get(name) {
            Some(task) => tasks_to_run.push(task.clone()),
            None => {
                eprintln!("❌ Bilinmeyen task: {}", name);
                exit(1);
            }
        }
    }

    // Thread-safe sonuç koleksiyonu
    let results: Arc<Mutex<Vec<TaskResult>>> = Arc::new(Mutex::new(Vec::new()));
    let mut handles = vec![];

    // Her task için thread başlat
    for task in tasks_to_run {
        let args_clone = args.to_vec();
        let results_clone = Arc::clone(&results);

        let handle = thread::spawn(move || {
            println!("🚀 [{}] Başlatılıyor...", task.name);

            let full_command = if args_clone.is_empty() {
                task.command.clone()
            } else {
                format!("{} {}", task.command, args_clone.join(" "))
            };

            let output = Command::new("sh").arg("-c").arg(&full_command).output();

            let result = match output {
                Ok(output) => {
                    let success = output.status.success();
                    let exit_code = output.status.code();

                    if success {
                        println!("✅ [{}] Tamamlandı", task.name);
                    } else {
                        println!("❌ [{}] Başarısız (exit: {:?})", task.name, exit_code);
                    }

                    TaskResult {
                        name: task.name.clone(),
                        success,
                        exit_code,
                    }
                }
                Err(e) => {
                    println!("❌ [{}] Hata: {}", task.name, e);
                    TaskResult {
                        name: task.name.clone(),
                        success: false,
                        exit_code: Some(1),
                    }
                }
            };

            results_clone.lock().unwrap().push(result);
        });

        handles.push(handle);
    }

    // Tüm thread'leri bekle
    for handle in handles {
        handle.join().unwrap();
    }

    // Sonuçları raporla
    let final_results = results.lock().unwrap();

    println!("");
    println!("📊 Paralel Çalıştırma Sonuçları:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let mut all_success = true;
    for result in final_results.iter() {
        let status = if result.success { "✅" } else { "❌" };
        println!("{} {} (exit: {:?})", status, result.name, result.exit_code);
        if !result.success {
            all_success = false;
        }
    }

    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    if all_success {
        println!("🎉 Tüm task'ler başarıyla tamamlandı!");
        exit(0);
    } else {
        println!("⚠️  Bazı task'ler başarısız oldu");
        exit(1);
    }
}

fn run_single_task(task: &Task, args: &[String]) {
    println!("📝 Task: {}", task.name);
    println!("🔧 Runner: {}", task.runner);
    println!("📖 Açıklama: {}", task.description);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    let full_command = if args.is_empty() {
        task.command.clone()
    } else {
        format!("{} {}", task.command, args.join(" "))
    };

    println!("→ Running: {}", full_command);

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

fn load_config(path: &str) -> Result<HashMap<String, Task>, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let mut tasks = HashMap::new();

    let mut current_task: Option<String> = None;
    let mut current_command = String::new();
    let mut current_description = String::new();
    let mut current_runner = String::from("shell");

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.ends_with(':')
            && !trimmed.starts_with(' ')
            && !trimmed.starts_with('\t')
            && !trimmed.starts_with("command:")
            && !trimmed.starts_with("description:")
            && !trimmed.starts_with("runner:")
        {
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

            current_task = Some(trimmed.trim_end_matches(':').to_string());
            current_command.clear();
            current_description.clear();
            current_runner = String::from("shell");
        } else if let Some(ref _name) = current_task {
            if trimmed.starts_with("command:") {
                current_command = extract_value(trimmed, "command:");
            } else if trimmed.starts_with("description:") {
                current_description = extract_value(trimmed, "description:");
            } else if trimmed.starts_with("runner:") {
                current_runner = extract_value(trimmed, "runner:");
            }
        }
    }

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
