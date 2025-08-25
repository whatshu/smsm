mod smsm;
mod ui;

use std::env;
use log::info;

fn main() {
    env_logger::init();

    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 && args[1] == "test" {
        println!("Running test...");
        smsm::test();
        println!("Test completed.");
        return;
    }

    println!("EC20 SMS Manager");
    println!("Choose mode:");
    println!("1. Test with sample data (dummy mode)");
    println!("2. Connect to EC20 module");
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read input");
    
    match input.trim() {
        "1" => {
            info!("Starting in dummy mode");
            match smsm::dummy_sms::DummySmsProvider::new("testdata/sms-3.dat") {
                Ok(provider) => {
                    if let Err(e) = ui::run_ui(Box::new(provider)) {
                        eprintln!("UI Error: {}", e);
                    }
                },
                Err(e) => eprintln!("Failed to initialize dummy provider: {}", e),
            }
        },
        "2" => {
            println!("Enter serial port (e.g., COM3 or /dev/ttyUSB0):");
            let mut port = String::new();
            std::io::stdin().read_line(&mut port).expect("Failed to read port");
            let port = port.trim();
            
            println!("Enter baud rate (default: 115200):");
            let mut baud = String::new();
            std::io::stdin().read_line(&mut baud).expect("Failed to read baud rate");
            let baud: u32 = baud.trim().parse().unwrap_or(115200);
            
            info!("Connecting to EC20 on {} at {} baud", port, baud);
            match smsm::ec20::Ec20SmsProvider::new(port, baud) {
                Ok(provider) => {
                    if let Err(e) = ui::run_ui(Box::new(provider)) {
                        eprintln!("UI Error: {}", e);
                    }
                },
                Err(e) => eprintln!("Failed to connect to EC20 module: {}", e),
            }
        },
        _ => {
            println!("Invalid choice. Exiting.");
        }
    }
}
