
use midir::MidiInput;
use std::error::Error;
use std::io;

fn main() -> Result<(), Box<dyn Error>> {
    println!("====================================");
    println!("       CUBE BABY MIDI MONITOR");
    println!("====================================");

    println!("\n--- PROCURANDO PORTA MIDI ---");

    let midi_in = MidiInput::new("Cube Baby MIDI Monitor")?;
    let input_ports = midi_in.ports();

    for (i, port) in input_ports.iter().enumerate() {
        println!("[{}] {}", i, midi_in.port_name(port)?);
    }

    let selected_port = input_ports
        .iter()
        .find(|port| {
            midi_in
                .port_name(port)
                .map(|name| name.to_ascii_lowercase().contains("usb-midi"))
                .unwrap_or(false)
        })
        .cloned();

    let port = match selected_port {
        Some(port) => port,
        None => {
            println!("\nNenhuma porta USB-Midi encontrada.");
            println!("Verifique a conexao do Cube Baby.");
            println!("\nPressione ENTER para sair.");
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            return Ok(());
        }
    };

    let port_name = midi_in.port_name(&port)?;

    println!("\nDispositivo encontrado: {}", port_name);
    println!("Abrindo somente a porta de entrada...");

    let connection = midi_in.connect(
        &port,
        "Cube Baby MIDI Monitor",
        |timestamp, message, _| {
            let hex = message
                .iter()
                .map(|byte| format!("{:02X}", byte))
                .collect::<Vec<String>>()
                .join(" ");

            println!("[{} ms] MIDI recebido: {}", timestamp, hex);
        },
        (),
    )?;

    println!("\n====================================");
    println!("MONITOR MIDI ATIVO");
    println!("Aguardando mensagens...");
    println!("Nenhuma mensagem sera transmitida.");
    println!("Pressione ENTER para encerrar.");
    println!("====================================");

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    drop(connection);

    println!("\nMonitor encerrado.");

    Ok(())
}

