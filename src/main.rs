use std::fs;
use std::path::Path;
use winreg::enums::*;
use winreg::RegKey;
use std::env;

fn main() {
    println!("🛡️  ZANVEXIS SHIELD - PERSISTENCE HUNTER 🛡️");
    println!("-------------------------------------------");

    // 1. Verificar Pasta de Inicialização (Startup Folder)
    println!("\n[1] Verificando Pasta de Inicialização...");
    if let Some(user_profile) = env::var_os("USERPROFILE") {
        let startup_path = Path::new(&user_profile)
            .join("AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Startup");
        
        if startup_path.exists() {
            if let Ok(entries) = fs::read_dir(startup_path) {
                for entry in entries.flatten() {
                    let file_name = entry.file_name();
                    println!("    ⚠️  ENCONTRADO ARQUIVO: {:?}", file_name);
                }
            }
        } else {
            println!("    Pasta Startup não encontrada ou inacessível.");
        }
    }

    // 2. Verificar Registro do Windows (Current User Run)
    println!("\n[2] Verificando Registro (HKEY_CURRENT_USER)...");
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = Path::new("Software").join("Microsoft").join("Windows").join("CurrentVersion").join("Run");
    
    // Aqui mudei para um loop "for" explícito que evita o erro de tipo
    if let Ok(key) = hkcu.open_subkey(&path) {
        for item in key.enum_values() {
            if let Ok((name, value)) = item {
                println!("    💾 REGISTRO: {} -> {}", name, value);
            }
        }
    }

    // 3. Verificar Registro do Windows (Local Machine Run)
    println!("\n[3] Verificando Registro (HKEY_LOCAL_MACHINE)...");
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(key) = hklm.open_subkey(&path) {
         for item in key.enum_values() {
            if let Ok((name, value)) = item {
                println!("    💾 SYSTEM: {} -> {}", name, value);
            }
        }
    }

    println!("\n-------------------------------------------");
    println!("✅ Varredura concluída.");
    println!("Pressione Enter para sair...");
    let _ = std::io::stdin().read_line(&mut String::new());
}