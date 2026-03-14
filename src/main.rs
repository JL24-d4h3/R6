use crate::server_logs::Log;

mod server_logs;

fn main() {

    let server_lines = vec![
        "INFO: El servidor ha iniciado correctamente",
        "WARN: La memoria RAM está al 85%",
        "Esto es basura que alguien escribió en el archivo",
        "FATAL: El disco duro se quemó",
        "ERROR: Base de datos desconectada",
        "INFO: Usuario 'jleon' inició sesión",
        "ERROR: No se pudo enviar el correo de confirmación",
    ];

    let critical_logs= server_lines
        .iter()
        .map(|line| Log::parse_log(line))
        .flatten()
        .filter(|log| log.level == "ERROR")
        .collect::<Vec<Log>>();

    println!("\n-----------------------------------");
    println!("REPORTE DE SERVIDOR");
    println!("-----------------------------------");

    critical_logs.iter().enumerate().for_each(|(i, log)| println!("{}. {}", i + 1, log.message));

    println!("-----------------------------------");
    println!("FIN DEL REPORTE");
    println!("-----------------------------------");
}
