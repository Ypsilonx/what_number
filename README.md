# What Number - Hra na hádání čísel

Jednoduchá konzolová hra napsaná v Rustu, kde hádáte náhodně vygenerované číslo od 1 do 100.

## Popis

Toto je můj první projekt v Rustu! Jedná se o klasickou hru "hádej číslo", kde:
- Program vygeneruje náhodné číslo od 1 do 100
- Hráč zadává tipy
- Program poskytuje nápovědy ("Moc malé!" nebo "Moc velké!")
- Hra pokračuje, dokud hráč neuhodne správné číslo

## Požadavky

- [Rust](https://www.rust-lang.org/tools/install) (verze 1.56 nebo novější)

## Instalace

1. Naklonujte tento repozitář:
```bash
git clone https://github.com/Ypsilonx/what_number.git
cd what_number
```

2. Projekt je připraven ke spuštění!

## Použití

Spusťte hru pomocí Cargo:

```bash
cargo run
```

Poté jednoduše sledujte instrukce v terminálu a zadávejte své tipy.

## Příklad hry

```
Hádej číslo!
Zadej svůj tip:
50
Tvůj tip: 50
Moc velké!
Zadej svůj tip:
25
Tvůj tip: 25
Moc malé!
Zadej svůj tip:
37
Tvůj tip: 37
Správně! Vyhrál jsi!
```

## Technologie

- **Rust** - programovací jazyk
- **rand** - knihovna pro generování náhodných čísel

## Učení Rustu

Tento projekt byl vytvořen jako cvičný projekt při učení Rustu. Demonstruje základní koncepty:
- Práce se vstupem/výstupem
- Správa chyb pomocí `Result` a `match`
- Použití externích knihoven (crates)
- Neměnitelnost a měnitelnost proměnných
- Životní cyklus a borrowing

## Licence

MIT

## Autor

Váš první Rust projekt! 🦀
