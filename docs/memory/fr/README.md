# pl2pl · Guide d’utilisation dans le navigateur · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Guide d’utilisation dans le navigateur

[Ouvrir le convertisseur](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Une fois la page chargée, vous pouvez travailler hors ligne. Les sources restent sur votre ordinateur.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Choisissez des fichiers, un dossier ou son dossier parent. Dans ce dernier cas, sélectionnez le projet parmi les sous-dossiers directs. Les partages réseau accessibles au système sont également utilisables.
2. **変換方法** — Choisissez un mode dans le tableau. B détecte le langage d’après l’extension. Pour C à F, choisissez les deux formats et essayez l’exemple.
3. **open-cpu** — Vérifiez les fichiers et la mémoire estimée. Saisissez la mémoire disponible en MiB pour être averti au seuil de 80 %. Au besoin, procédez par lots.
4. **変換する → ZIP** — Lancez la conversion et téléchargez le ZIP. Examinez le rapport et les mentions TODO, puis testez le code produit.

Toute modification de la sélection actualise l’estimation de la mémoire nécessaire. Si la conversion d’un fichier échoue, cliquez sur « このファイルを外す » pour l’exclure, vérifiez les autres fichiers et réessayez. Le mode D permet uniquement d’additionner et de soustraire des entiers.

Saisissez la formule, choisissez le langage et cliquez sur « 計算する ». Le code affiche le numérateur puis le dénominateur de la fraction déjà calculée. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Guide d’utilisation dans le navigateur | pl2pl |
| --- | --- | --- |
| A | Conversion individuelle | 20 + 10 |
| B | Dossier mixte | Rust · Python · Go · C · Fortran |
| C | Opérations mémoire | 13 → 156 |
| D | Calcul entier | 35 → 1,190 |
| E | Titre fixe | 7 → 42 |
| F | Titre avec variable | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Chaque fichier est traité séparément. Migrez les dépendances et vérifiez l’application complète.

### B · Dossier mixte

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Calcul entier · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl traduit les opérations mémoire prises en charge. RMojo utilise son module intégré rmem. Les autres langages accèdent à l’ABI C de RMojo-Memory à l’aide d’identifiants entiers.

2RFaRea lit quatre octets et génère du code Rust qui affiche la valeur à l’aide de RFaRea.

RFaRea · memory

```rust
use rfarea::memory::{bytes, render_le, Buffer, MemoryError};

fn main() -> Result<(), MemoryError> {
    let mut data = [0_u8; 5];
    assert!(bytes::copy(&mut data[1..], &305419896_u32.to_le_bytes()));
    let direct = render_le(&data, 1)?;

    let mut buffer = Buffer::new(5)?;
    buffer.write_le(1, 305419896)?;
    let managed = buffer.render_le(1)?;
    assert_eq!(direct, managed);
    println!("{direct}");
    Ok(())
}
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
