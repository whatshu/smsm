pub mod ec20;
pub mod dummy_sms;

pub mod message;

pub trait SmsProvider {
    fn send_sms(&self, receiver: &str, content: &str) -> Result<(), String>;
    fn receive_sms(&self) -> Result<Vec<message::Message>, String>;
}

pub fn test() {
    let dummy = dummy_sms::DummySmsProvider::new("testdata/sms-3.dat").unwrap();
    let messages = dummy.receive_sms().unwrap();

    println!("Received {} messages", messages.len());

    for message in &messages {
        println!("message dump: {}", message.dump());
    }

}
