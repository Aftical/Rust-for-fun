use std::io;
fn main() {
    let _name = "Hi, Acchan!"; // is she like me?
    let _age = 17;

    let message = "Acchan is so kawaii!!";
    let danger = "Where's my Baseball Bat?";

    let is_acchan_kawaii = true;
    let secretmessage = "Acchan is SUPERDUPERCUTIESEISYPRETTY!! >~<";
    let mut put = String::new();

    println!("is Acchan kawaii?");
    io::stdin().read_line(&mut put).expect("good answer only!");
    if put.trim() == "Yes!" {
        println!("{}", message.trim());
    } else {
        println!("{}", danger.trim());
    }
    println!(" ");
    if is_acchan_kawaii == true {
        println!("{}", secretmessage.trim());
    }
    
}
