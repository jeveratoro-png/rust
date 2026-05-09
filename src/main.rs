use std::io::{prelude::*, BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const DIRECCION: &str = "127.0.0.1:7878";
const HTML_INDEX: &str = "<!DOCTYPE html>\n<html lang=\"es\">\n<head>\n    <meta charset=\"UTF-8\">\n    <title>Servidor en Rust</title>\n</head>\n<body>\n    <h1>Servidor en Rust</h1>\n    <p>Bienvenido a este servidor HTTP minimalista.</p>\n    <p>Hora actual: {}</p>\n</body>\n</html>";
const HTML_404: &str = "<!DOCTYPE html>\n<html lang=\"es\">\n<head>\n    <meta charset=\"UTF-8\">\n    <title>404 No Encontrado</title>\n</head>\n<body>\n    <h1>404 NOT FOUND</h1>\n    <p>La ruta solicitada no existe en este servidor.</p>\n</body>\n</html>";

fn main() {
    // Inicia el servidor TCP en la dirección especificada.
    let listener = TcpListener::bind(DIRECCION).unwrap_or_else(|error| {
        eprintln!("Error iniciando servidor: {}", error);
        std::process::exit(1);
    });

    println!("Servidor HTTP en http://{}", DIRECCION);
    println!("Manejo de conexiones");

    // incoming() devuelve Result<TcpStream, Error>. flatten() descarta errores de aceptación
    // y evita usar unwrap() dentro del bucle, lo que mantiene el servidor vivo.
    for stream in listener.incoming().flatten() {
        thread::spawn(move || manejar_conexion(stream));
    }
}

/// Maneja una conexión TCP entrante y responde según la ruta HTTP solicitada.
fn manejar_conexion(mut stream: TcpStream) {
    let cliente = stream.peer_addr().map_or_else(|_| String::from("desconocido"), |addr| addr.to_string());
    let lector = BufReader::new(&mut stream);

    let request_lines = lector
        .lines()
        .map(|l| l.unwrap_or_default())
        .take_while(|l| !l.is_empty())
        .collect::<Vec<String>>();

    let request_line = request_lines.get(0).map(String::as_str).unwrap_or("GET / HTTP/1.1");
    let ruta = request_line.split_whitespace().nth(1).unwrap_or("/");

    println!("{} -> {}", cliente, ruta);

    let (status_line, content_type, contenido) = match ruta {
        "/" => {
            let hora_actual = obtener_hora_actual();
            let cuerpo = HTML_INDEX.replace("{}", &hora_actual);
            ("HTTP/1.1 200 OK", "text/html; charset=utf-8", cuerpo)
        }
        "/info" => {
            let hora_actual = obtener_hora_actual();
            let cuerpo = format!(
                "{{\n  \"servidor\": \"Rust HTTP\",\n  \"version\": \"1.0\",\n  \"hora\": \"{}\"\n}}",
                hora_actual
            );
            ("HTTP/1.1 200 OK", "application/json", cuerpo)
        }
        _ => ("HTTP/1.1 404 NOT FOUND", "text/html; charset=utf-8", String::from(HTML_404)),
    };

    let respuesta = format!(
        "{}\r\n{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status_line,
        format!("Content-Type: {}", content_type),
        contenido.len(),
        contenido
    );

    // HTTP usa CRLF (\r\n) para delimitar líneas porque el protocolo define
    // finales de línea de forma explícita así, evitando ambigüedades entre
    // diferentes sistemas operativos que pueden usar solo \n o solo \r.
    if let Err(error) = stream.write_all(respuesta.as_bytes()) {
        eprintln!("Error escribiendo respuesta: {}", error);
    }
}

/// Devuelve una representación simple de la hora actual usando SystemTime.
fn obtener_hora_actual() -> String {
    let ahora = SystemTime::now();

    match ahora.duration_since(UNIX_EPOCH) {
        Ok(duracion) => format!("{}.{:09} UTC", duracion.as_secs(), duracion.subsec_nanos()),
        Err(error) => format!("Error obteniendo hora: {:?}", error),
    }
}
