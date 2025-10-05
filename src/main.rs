use std::io;

fn main() {
    println!("=== To-Do List CLI ===");
    println!("Ketik 'help' untuk melihat perintah.");

    let mut todos: Vec<String> = Vec::new();

    loop {
        let mut input = String::new();
        print!("> ");
        use std::io::Write;
        std::io::stdout().flush().unwrap();

        io::stdin().read_line(&mut input).expect("Gagal membaca input");
        let command = input.trim();

        match command {
            "help" => {
                println!("Perintah tersedia:");
                println!(" add <tugas>   -> Tambah tugas baru");
                println!(" list          -> Lihat semua tugas");
                println!(" remove <id>   -> Hapus tugas berdasarkan nomor");
                println!(" exit          -> Keluar aplikasi");
            }
            cmd if cmd.starts_with("add ") => {
                let task = cmd.strip_prefix("add ").unwrap().to_string();
                todos.push(task);
                println!("Tugas berhasil ditambahkan!");
            }
            "list" => {
                if todos.is_empty() {
                    println!("Belum ada tugas.");
                } else {
                    println!("Daftar Tugas:");
                    for (i, task) in todos.iter().enumerate() {
                        println!(" {}. {}", i + 1, task);
                    }
                }
            }
            cmd if cmd.starts_with("remove ") => {
                if let Some(num_str) = cmd.strip_prefix("remove ") {
                    if let Ok(index) = num_str.parse::<usize>() {
                        if index > 0 && index <= todos.len() {
                            todos.remove(index - 1);
                            println!("Tugas berhasil dihapus!");
                        } else {
                            println!("Nomor tugas tidak valid.");
                        }
                    } else {
                        println!("Gunakan angka setelah 'remove'.");
                    }
                }
            }
            "exit" => {
                println!("Sampai jumpa 👋");
                break;
            }
            "" => {}
            _ => {
                println!("Perintah tidak dikenal. Ketik 'help'.");
            }
        }
    }
}
