use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main(){
    let numero_secreto = rand::rng().random_range(1..=100);

    println!("¡Adivina el número!");
    
    loop {
        let mut guess = String::new();
    
        println!("Por favor ingresa tu sugerencia.");
        
        io::stdin()
            .read_line(&mut guess)
            .expect("Error al leer la línea");
            
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        
        println!("Tu número es: {guess}");
        
        match guess.cmp(&numero_secreto) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}