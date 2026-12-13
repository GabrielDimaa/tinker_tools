//! Execução do git, do gh e do navegador.
use std::{
    io,
    process::{Command, Output, Stdio},
};

pub fn command(program: &str) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // CREATE_NO_WINDOW
    command
}

pub fn run(mut command: Command) -> Result<Output, String> {
    command.output().map_err(|e| {
        let program = command.get_program().display();
        match e.kind() {
            io::ErrorKind::NotFound => {
                format!("O {program} não está instalado. Instale-o e abra o app de novo.")
            }
            _ => format!("Não foi possível executar o {program}: {e}"),
        }
    })
}

/// Abre no navegador padrão. Quem chama garante que é um endereço https.
pub fn browse(url: &str) -> Result<(), String> {
    open::that_detached(url).map_err(|e| format!("Não foi possível abrir o navegador: {e}"))
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_string()
}
