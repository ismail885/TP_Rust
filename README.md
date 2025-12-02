# TP_Rust : Système de gestion de bibliothèque

## Description:
Système de gestion de livre dans une bibliothèque avec l'ajout d'un livre (titre, auteur et année), l'emprunt et le retour via le titre, l'affichage de tous les livres  et l'affichage des livres disponibles.


## Choix techniques:

### Structure:

+ Un livre est représenté par cette struct: 
    `struct Livre {
        titre : String, 
        auteur : String, 
        annee: u32, 
        disponible: bool,
    }`

+ Ensuite les  livres sont enregistrés dans un `Vec<Livre>`.
+ Les fonctions sont séparés pour chaque action dans la gestion de la bibliothèque:
    - ajouter
    - emprunter
    - retourner
    - afficher_tous
    - afficher_disponible.

+ `#[derive(Debug)]` pour simplifier l'affichage en debug.
+ Gestion d'entrée et de validation:
    - trim() permet de suprimer les espaces et les sauts de ligne avant de stokcer les valeurs d'entrées.
    - to_lowercase() permet de normaliser une chaîne en miniscules pour comparer les titres sans tenir compte des majuscules
    - parse() permet de convertir une chaîne de caractères en un autre type.