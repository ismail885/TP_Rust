use std::io::{self, Write};

#[derive(Debug)]
struct Livre {
    titre : String,
    auteur : String,
    annee: u32,
    disponible: bool,
}

fn main() {
    let mut bibliotheque: Vec<Livre> = Vec::new();

    println!("=======Bibliothèque=======");
   
    loop {
        println!("\n----------Menu----------");
        println!("1. Ajouter un livre");
        println!("2. Emprunter un livre");
        println!("3. Retourner un livre");
        println!("4. Afficher les livres");
        println!("5. Voir tous les livres disponibles");
        println!("6. Quitter");

        println!("Votre choix : ");
        io::stdout().flush().unwrap();

        let mut choix = String::new();
        io::stdin().read_line(&mut choix).unwrap();
        let choix = choix.trim();

        println!("{}", choix);
        io::stdout().flush().unwrap();
        
        
        match choix {
            "1" => ajouter(&mut bibliotheque),
            "2" => emprunter(&mut bibliotheque),
            "3" => retourner(&mut bibliotheque),
            "4" => afficher_tous(&bibliotheque),
            "5" => afficher_disponible(&bibliotheque),
            "6" => {
                break;
            }
            _ => println!("Choix invalide"),
        }
    
    }

}

fn ajouter(livres: &mut Vec<Livre>) {
    println!("Titre: ");
    io::stdout().flush().unwrap();
    let mut titre = String::new();
    io::stdin().read_line(&mut titre).unwrap();
    let titre = titre.trim().to_string();

    if titre.is_empty() {
        println!("Titre vide");
        return;
    }

    for livre in livres.iter() {
        if livre.titre.to_lowercase() == titre.to_lowercase() {
            println!("Livre déjà existant");
            return;
        }
    }

    println!("Auteur: ");
    io::stdout().flush().unwrap();
    let mut auteur = String::new();
    io::stdin().read_line(&mut auteur).unwrap();
    let auteur = auteur.trim().to_string();

    if auteur.is_empty() {
        println!("Auteur vide");
        return;
    }

    println!("Année: ");
    io::stdout().flush().unwrap();
    let mut annee_text = String::new();
    io::stdin().read_line(&mut annee_text).unwrap();

    let annee: u32 = match annee_text.trim().parse() {
        Ok(n)  if n > 0 => n,
        _ => {
            println!("Année invalide");
            return;
        }
    };

    livres.push(Livre {
        titre,
        auteur,
        annee,
        disponible: true,
    });

    println!("Livre ajouté")
}

fn emprunter(livres: &mut  Vec<Livre>) {
    if livres.is_empty() {
        println!("Auncun livre trouvé dans la bibliothèque");
        return;
    }

    println!("Titre: ");
    io::stdout().flush().unwrap();

    let mut titre = String::new();
    io::stdin().read_line(&mut titre).unwrap();
    let titre = titre.trim();

     for livre in livres.iter_mut() {
        if livre.titre.to_lowercase() == titre.to_lowercase() {
            if livre.disponible {
                livre.disponible  =  false;
                println!("Livre '{}' emprunté", livre.titre);
            } else {
                println!("Le  livre '{}' est déjà emprunté", livre.titre);
            }
            return;
        }
    }
    println!("Livre introuvable");
}

fn retourner(livres: &mut Vec<Livre>) {
    if livres.is_empty() {
        println!("Aucun livre trouvé dans la bibliothèque");
        return;
    }

    println!("Titre:");
    io::stdout().flush().unwrap();

    let mut titre = String::new();
    io::stdin().read_line(&mut titre).unwrap();
    let titre = titre.trim();

    for livre in livres.iter_mut() {
        if livre.titre.to_lowercase() == titre.to_lowercase() {
            if !livre.disponible {
                livre.disponible = true;
                println!("Livre '{}' retourné", livre.titre);
            } else {
                println!("Livre '{}' est déjà disponible", livre.titre);
            }
            return;
        }
    }
    println!("Livre introuvable");
}


fn afficher_tous(livres: &Vec<Livre>) {
   if livres.is_empty() {
        println!("Aucun livre trouvé dans la bibliothèque");
        return;
    }

    for (i, livre) in livres.iter().enumerate()  {
        let status  = if livre.disponible { "Disponible" } else { "Emprunté" };
        println!("{}. {} - {} ({}) [{}]", i+1, livre.titre, livre.auteur, livre.annee, status);

    }
}

fn afficher_disponible(livres: &Vec<Livre>) {
    let dispo: Vec<&Livre> = livres.iter()
        .filter(|l| l.disponible)
        .collect();
    
    if dispo.is_empty() {
        println!("Auncun livre n'est disponible");
        return;
    }

    for (i, livre) in dispo.iter().enumerate() {
        println!("{}. {} - {} ({})", i+1, livre.titre, livre.auteur, livre.annee);
    }
}