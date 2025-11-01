// Importujeme potřebné části ze standardní knihovny (std) a externí knihovny (rand)
use std::io; // Pro práci se vstupem/výstupem
use rand::Rng; // Pro generování náhodných čísel (Rng je "trait", který to umožňuje)
use std::cmp::Ordering; // Pro porovnávání čísel (dává nám enum Ordering::Less, ::Greater, ::Equal)

fn main() {
    println!("Hádej číslo!");

    // 1. Generování tajného čísla
    // Vytvoříme instanci generátoru náhodných čísel vázanou na aktuální vlákno
    let secret_number = rand::thread_rng().gen_range(1..=100);
    // gen_range(1..=100) zahrnuje 1 i 100. (1..100 by bylo 1-99)
    // 'let' vytváří neměnnou (immutable) proměnnou.

    // Ponecháme pro testování:
    // println!("Tajné číslo je: {}", secret_number);

    // 2. Smyčka pro hádání
    loop {
        println!("Zadej svůj tip:");

        // 3. Zpracování vstupu
        // 'let mut' vytváří měnitelnou (mutable) proměnnou
        let mut guess = String::new(); // Vytvoříme nový, prázdný String

        io::stdin()
            .read_line(&mut guess) // Přečteme řádek z terminálu
            // &mut guess -> předáváme měnitelnou referenci (borrow) na náš String
            .expect("Nepodařilo se přečíst řádek"); // Základní ošetření chyby (panic, pokud selže)

        // 4. Konverze a ošetření chyb (String -> u32)
        // Rust je silně typovaný. Musíme 'guess' (String) převést na číslo.
        // Použijeme "shadowing" - znovu deklarujeme proměnnou 'guess' s jiným typem.
        let guess: u32 = match guess.trim().parse() {
            // .trim() odstraní bílé znaky (včetně \n z Enteru)
            // .parse() se pokusí převést string na číslo (typ odvodí z naší anotace ': u32')
            // .parse() vrací 'Result' (buď Ok(číslo) nebo Err(chyba))

            // Použijeme 'match' (obdoba switch) pro zpracování 'Result'
            Ok(num) => num, // Pokud byl převod úspěšný, 'num' je naše číslo
            Err(_) => {
                // Pokud selhal (uživatel zadal "abc"), vypíšeme chybu a pokračujeme smyčkou
                println!("Prosím, zadej číslo!");
                continue; // 'continue' přeskočí zbytek smyčky a začne novou iteraci
            }
        };

        println!("Tvůj tip: {}", guess);

        // 5. Porovnání
        // 'match' porovná výsledek 'guess.cmp(&secret_number)'
        match guess.cmp(&secret_number) {
            // .cmp() porovná dvě hodnoty a vrátí enum 'Ordering'
            // &secret_number -> předáváme neměnitelnou referenci (borrow)
            Ordering::Less => println!("Moc malé!"),
            Ordering::Greater => println!("Moc velké!"),
            Ordering::Equal => {
                println!("Správně! Vyhrál jsi!");
                break; // 'break' ukončí smyčku 'loop'
            }
        }
    } // Konec 'loop'
}