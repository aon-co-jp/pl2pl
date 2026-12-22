# RMojo-Memory

RMojo-Memory est une bibliothèque Rust de buffers d’octets bornés, avec une ABI C stable fondée sur des identifiants entiers. Les programmes échangent des identifiants, des décalages, des valeurs et des longueurs ; aucun pointeur brut fourni par l’appelant n’est transmis à Rust. pl2pl utilise cette ABI comme contrat commun pour les opérations mémoire prises en charge.

## Interfaces par langage

Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby et GnuCOBOL ont été exécutés dans les tests décrits ci-dessous. Modular Mojo 1.3.0 a chargé la bibliothèque Rust via `OwnedDLHandle` sous Linux. VC++ dispose d’un en-tête et d’un exemple, mais MSVC n’a pas été testé. Java, Go et les autres interfaces ABI sont documentés uniquement.

## Opérations et limites

- Allocation et libération, remplissage, copie sans chevauchement, déplacement compatible avec le chevauchement, comparaison d’octets et lecture/écriture `u32` little-endian.
- Maximum de 20 000 000 octets par buffer, 64 Mio au total et 4 096 identifiants.
- `memcpy` refuse les régions qui se chevauchent ; utilisez `memmove` si elles peuvent se chevaucher. `memcmp` renvoie -1, 0 ou 1.
- L’ABI n’expose ni pointeurs Rust bruts, ni `MaybeUninit`, ni conversions de représentation non vérifiées. Libérez chaque buffer avec `free`.

## Compilation et tests

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Le test de la bibliothèque a été exécuté sous WSL Ubuntu 24.04. Mojo 1.3.0 a affiché `90`, `-1`, `120` et `305419896` via `OwnedDLHandle`. La matrice pl2pl à deux entrées a réussi avec Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby et GnuCOBOL ; elle n’a pas compilé le code généré avec le compilateur Mojo officiel. VC++, Java, Go et les autres plateformes restent à vérifier.

Consultez [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) et [RESUME.md](RESUME.md).
