# 🛡️ Zanvexis Shield - The Persistence Hunter

> Uma ferramenta de CLI em Rust para detectar mecanismos de persistência de malwares no Windows.

![Rust](https://img.shields.io/badge/Made_with-Rust-orange?style=for-the-badge&logo=rust)
![Platform](https://img.shields.io/badge/Platform-Windows-blue?style=for-the-badge&logo=windows)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

## 📖 Sobre o Projeto

Desenvolvi esta ferramenta após analisar vetores de ataque comuns em malwares do tipo *Infostealers* e *Droppers* que visam desenvolvedores Web3. 

O **Persistence Hunter** varre os locais mais comuns onde malwares se escondem para iniciar junto com o sistema operacional, permitindo que o usuário identifique scripts maliciosos (VBS, BAT, EXE) que tentam rodar silenciosamente.

## 🚀 Funcionalidades

- **Varredura de Inicialização:** Verifica a pasta `shell:startup` do usuário.
- **Varredura de Registro (HKCU):** Checa a chave `Software\Microsoft\Windows\CurrentVersion\Run` do usuário atual.
- **Varredura de Registro (HKLM):** Checa a chave de sistema (requer Admin) para persistência global.
- **Performance:** Construído em Rust para ser leve, rápido e seguro (Memory Safe).

## 🛠️ Como Usar

### Pré-requisitos
- Rust instalado (Cargo).
- Sistema Operacional Windows.

### Rodando localmente

1. Clone o repositório:
   ```bash
   git clone [https://github.com/SEU_USUARIO/persistence_hunter.git](https://github.com/SEU_USUARIO/persistence_hunter.git)
   cd persistence_hunter
Execute o scanner:

Bash

cargo run
Gerando o Executável (.exe)
Para criar um arquivo portátil para usar em qualquer máquina:

Bash

cargo build --release
O executável estará em: target/release/persistence_hunter.exe

📦 Dependências
winreg - Para leitura segura do Registro do Windows.

⚠️ Aviso Legal
Esta ferramenta é destinada para fins educacionais e de autodefesa digital. O autor não se responsabiliza pelo uso indevido. Sempre verifique o código antes de executar ferramentas de segurança.
