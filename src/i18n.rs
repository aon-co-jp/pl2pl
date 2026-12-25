//! 変換後のコードに付けるコメントの言語切り替え。
//!
//! 既定は **日本語+英語**(`ja,en`、2つを ` / ` でつなぐ)。`--lang` で選べる(1〜4言語、順序は指定どおり。英語だけ・英語+他1言語・日本語+他1言語も可):
//! `--lang en` / `--lang en,fr` / `--lang ja,en,fr,ar`(最大4言語)。
//! 対応: ja・en が正本。ほかの20か国語(zh・zh-TW・ko・de・fr・es・pt・ru・it・nl・pl・tr・vi・th・id・hi・sv・uk・cs・el)
//! +アラビア語(ar)+ペルシャ語(fa)は AI 翻訳で、ネイティブの確認はまだ(誤訳は Issue で教えてください)。
//! 辞書に無い言語コードを指定したら、英語にそろえる。
//!
//! Comments added to converted code. Default: Japanese + English. Choose with `--lang`
//! (`en`, `en,fr`, up to 4 languages). ja and en are the source of truth; the other 20 languages plus Arabic and
//! Persian are AI translations not yet checked by native speakers. Unknown codes fall back to English.

use std::cell::RefCell;

/// 選べる言語(日本語・英語、世界20か国語、アラビア語、ペルシャ語)
pub const LANGS: &[&str] = &[
    "ja", "en", "zh", "zh-TW", "ko", "de", "fr", "es", "pt", "ru", "it", "nl", "pl", "tr", "vi",
    "th", "id", "hi", "sv", "uk", "cs", "el", "ar", "fa",
];

/// 同時に選べる言語の最大数(ユーザー指定: 最大4言語)
pub const MAX_LANGS: usize = 4;

thread_local! {
    static SEL: RefCell<Vec<String>> = RefCell::new(vec!["ja".into(), "en".into()]);
}

/// `--lang` の値を設定する。`all` は全言語、空や不明な指定は既定(ja,en)のまま。
pub fn set_lang(spec: &str) {
    // 1〜4言語、順序は指定どおり(en だけ・en+他1言語・ja+他1言語・…も可)。重複と未対応コードは除き、5つ目以降は無視
    let mut v: Vec<String> = vec![];
    for s in spec.split(',').map(|s| s.trim()) {
        if LANGS.contains(&s) && !v.iter().any(|x| x == s) && v.len() < MAX_LANGS {
            v.push(s.to_string());
        }
    }
    if !v.is_empty() {
        SEL.with(|s| *s.borrow_mut() = v);
    }
}

/// 辞書の1項目(言語ごとの文)。`{名前}` は後で置き換える。
fn text(key: &str, lang: &str) -> &'static str {
    // (ja, en, zh, zh-TW, ko, de, fr, es, pt, ru, it, nl, pl, tr, vi, th, id, hi, sv, uk, cs, el, ar, fa) の順
    let row: [&'static str; 24] = match key {
        "unsafe_reason" => [
            "理由: 元の C のポインター操作。範囲・NULL は呼び出し側が保証",
            "reason: pointer operation from the original C; the caller guarantees range and NULL",
            "原因:来自原 C 的指针操作;范围和 NULL 由调用方保证",
            "原因:來自原 C 的指標操作;範圍與 NULL 由呼叫方保證",
            "이유: 원래 C의 포인터 연산. 범위와 NULL은 호출하는 쪽이 보장",
            "Grund: Zeigeroperation aus dem ursprünglichen C; Bereich und NULL sichert der Aufrufer zu",
            "raison : opération sur pointeur issue du C d'origine ; l'appelant garantit les bornes et NULL",
            "motivo: operación con punteros del C original; quien llama garantiza el rango y NULL",
            "motivo: operação com ponteiros do C original; quem chama garante o intervalo e NULL",
            "причина: операция с указателем из исходного C; диапазон и NULL гарантирует вызывающий код",
            "motivo: operazione su puntatore del C originale; intervallo e NULL sono garantiti da chi chiama",
            "reden: pointerbewerking uit de oorspronkelijke C; bereik en NULL worden door de aanroeper gegarandeerd",
            "powód: operacja na wskaźniku z oryginalnego C; zakres i NULL gwarantuje wywołujący",
            "neden: özgün C'deki işaretçi işlemi; aralık ve NULL güvencesini çağıran verir",
            "lý do: thao tác con trỏ từ C gốc; phạm vi và NULL do bên gọi đảm bảo",
            "เหตุผล: การดำเนินการตัวชี้จาก C เดิม ผู้เรียกเป็นผู้รับประกันช่วงและ NULL",
            "alasan: operasi pointer dari C asli; rentang dan NULL dijamin oleh pemanggil",
            "कारण: मूल C का पॉइंटर संचालन; सीमा और NULL की गारंटी कॉल करने वाला देता है",
            "orsak: pekaroperation från den ursprungliga C-koden; anroparen garanterar intervall och NULL",
            "причина: операція з вказівником з вихідного C; діапазон і NULL гарантує викликач",
            "důvod: operace s ukazatelem z původního C; rozsah a NULL zaručuje volající",
            "αιτία: λειτουργία δείκτη από το αρχικό C· το εύρος και το NULL εγγυάται ο καλών",
            "السبب: عملية مؤشر من لغة C الأصلية؛ المستدعي يضمن النطاق وNULL",
            "دلیل: عملیات اشاره‌گر از C اصلی؛ فراخواننده محدوده و NULL را تضمین می‌کند",
        ],
        "c_fn_doc" => [
            "元の C(行 {line}): `{src}`。引数・戻り値は同じ意味の Rust の型に変換済み。",
            "From C (line {line}): `{src}`. Arguments and return value are converted to equivalent Rust types.",
            "来自 C(第 {line} 行):`{src}`。参数和返回值已转换为含义相同的 Rust 类型。",
            "來自 C(第 {line} 行):`{src}`。參數與回傳值已轉換為意義相同的 Rust 型別。",
            "원래 C(줄 {line}): `{src}`. 인수와 반환값은 같은 의미의 Rust 타입으로 변환됨.",
            "Aus C (Zeile {line}): `{src}`. Argumente und Rückgabewert sind in gleichwertige Rust-Typen umgesetzt.",
            "Depuis C (ligne {line}) : `{src}`. Arguments et valeur de retour convertis en types Rust équivalents.",
            "Desde C (línea {line}): `{src}`. Argumentos y valor de retorno convertidos a tipos Rust equivalentes.",
            "Do C (linha {line}): `{src}`. Argumentos e valor de retorno convertidos para tipos Rust equivalentes.",
            "Из C (строка {line}): `{src}`. Аргументы и возвращаемое значение преобразованы в эквивалентные типы Rust.",
            "Da C (riga {line}): `{src}`. Argomenti e valore di ritorno convertiti in tipi Rust equivalenti.",
            "Uit C (regel {line}): `{src}`. Argumenten en retourwaarde zijn omgezet naar gelijkwaardige Rust-typen.",
            "Z C (wiersz {line}): `{src}`. Argumenty i wartość zwracana zostały zamienione na równoważne typy Rusta.",
            "C'den (satır {line}): `{src}`. Bağımsız değişkenler ve dönüş değeri eşdeğer Rust türlerine çevrildi.",
            "Từ C (dòng {line}): `{src}`. Đối số và giá trị trả về đã được chuyển sang kiểu Rust tương đương.",
            "จาก C (บรรทัด {line}): `{src}` อาร์กิวเมนต์และค่าที่คืนถูกแปลงเป็นชนิดของ Rust ที่เทียบเท่า",
            "Dari C (baris {line}): `{src}`. Argumen dan nilai kembali dikonversi ke tipe Rust yang setara.",
            "C से (पंक्ति {line}): `{src}`। तर्क और वापसी मान समतुल्य Rust प्रकारों में बदले गए हैं।",
            "Från C (rad {line}): `{src}`. Argument och returvärde är omvandlade till motsvarande Rust-typer.",
            "З C (рядок {line}): `{src}`. Аргументи й значення, що повертається, перетворено на еквівалентні типи Rust.",
            "Z C (řádek {line}): `{src}`. Argumenty a návratová hodnota jsou převedeny na rovnocenné typy Rustu.",
            "Από C (γραμμή {line}): `{src}`. Τα ορίσματα και η τιμή επιστροφής μετατράπηκαν σε ισοδύναμους τύπους Rust.",
            "من C (السطر {line}): `{src}`. حُوّلت المعاملات وقيمة الإرجاع إلى أنواع Rust مكافئة.",
            "از C (خط {line}): `{src}`. آرگومان‌ها و مقدار بازگشتی به نوع‌های هم‌ارز Rust تبدیل شدند.",
        ],
        "fn_from" => [
            "元の {from} の関数 `{n}`。pl2pl {tool} で変換",
            "Original {from} function `{n}`, converted by pl2pl {tool}",
            "原 {from} 函数 `{n}`,由 pl2pl {tool} 转换",
            "原 {from} 函式 `{n}`,由 pl2pl {tool} 轉換",
            "원래 {from} 함수 `{n}`, pl2pl {tool}로 변환",
            "Ursprüngliche {from}-Funktion `{n}`, mit pl2pl {tool} umgesetzt",
            "Fonction {from} d'origine `{n}`, convertie par pl2pl {tool}",
            "Función {from} original `{n}`, convertida con pl2pl {tool}",
            "Função {from} original `{n}`, convertida com pl2pl {tool}",
            "Исходная функция {from} `{n}`, преобразована pl2pl {tool}",
            "Funzione {from} originale `{n}`, convertita con pl2pl {tool}",
            "Oorspronkelijke {from}-functie `{n}`, omgezet met pl2pl {tool}",
            "Oryginalna funkcja {from} `{n}`, przekonwertowana przez pl2pl {tool}",
            "Özgün {from} işlevi `{n}`, pl2pl {tool} ile dönüştürüldü",
            "Hàm {from} gốc `{n}`, được pl2pl {tool} chuyển đổi",
            "ฟังก์ชัน {from} เดิม `{n}` แปลงด้วย pl2pl {tool}",
            "Fungsi {from} asli `{n}`, dikonversi oleh pl2pl {tool}",
            "मूल {from} फ़ंक्शन `{n}`, pl2pl {tool} द्वारा रूपांतरित",
            "Ursprunglig {from}-funktion `{n}`, konverterad med pl2pl {tool}",
            "Вихідна функція {from} `{n}`, перетворена pl2pl {tool}",
            "Původní funkce {from} `{n}`, převedena pomocí pl2pl {tool}",
            "Αρχική συνάρτηση {from} `{n}`, μετατράπηκε με pl2pl {tool}",
            "دالة {from} الأصلية `{n}`، حُوّلت بواسطة pl2pl {tool}",
            "تابع {from} اصلی `{n}`، با pl2pl {tool} تبدیل شد",
        ],
        "fn_from_void" => [
            "元の {from} の関数 `{n}`(戻り値なし)。pl2pl {tool} で変換",
            "Original {from} function `{n}` (no return value), converted by pl2pl {tool}",
            "原 {from} 函数 `{n}`(无返回值),由 pl2pl {tool} 转换",
            "原 {from} 函式 `{n}`(無回傳值),由 pl2pl {tool} 轉換",
            "원래 {from} 함수 `{n}`(반환값 없음), pl2pl {tool}로 변환",
            "Ursprüngliche {from}-Funktion `{n}` (ohne Rückgabewert), mit pl2pl {tool} umgesetzt",
            "Fonction {from} d'origine `{n}` (sans valeur de retour), convertie par pl2pl {tool}",
            "Función {from} original `{n}` (sin valor de retorno), convertida con pl2pl {tool}",
            "Função {from} original `{n}` (sem valor de retorno), convertida com pl2pl {tool}",
            "Исходная функция {from} `{n}` (без возвращаемого значения), преобразована pl2pl {tool}",
            "Funzione {from} originale `{n}` (senza valore di ritorno), convertita con pl2pl {tool}",
            "Oorspronkelijke {from}-functie `{n}` (zonder retourwaarde), omgezet met pl2pl {tool}",
            "Oryginalna funkcja {from} `{n}` (bez wartości zwracanej), przekonwertowana przez pl2pl {tool}",
            "Özgün {from} işlevi `{n}` (dönüş değeri yok), pl2pl {tool} ile dönüştürüldü",
            "Hàm {from} gốc `{n}` (không có giá trị trả về), được pl2pl {tool} chuyển đổi",
            "ฟังก์ชัน {from} เดิม `{n}` (ไม่มีค่าที่คืน) แปลงด้วย pl2pl {tool}",
            "Fungsi {from} asli `{n}` (tanpa nilai kembali), dikonversi oleh pl2pl {tool}",
            "मूल {from} फ़ंक्शन `{n}` (कोई वापसी मान नहीं), pl2pl {tool} द्वारा रूपांतरित",
            "Ursprunglig {from}-funktion `{n}` (utan returvärde), konverterad med pl2pl {tool}",
            "Вихідна функція {from} `{n}` (без значення, що повертається), перетворена pl2pl {tool}",
            "Původní funkce {from} `{n}` (bez návratové hodnoty), převedena pomocí pl2pl {tool}",
            "Αρχική συνάρτηση {from} `{n}` (χωρίς τιμή επιστροφής), μετατράπηκε με pl2pl {tool}",
            "دالة {from} الأصلية `{n}` (بلا قيمة إرجاع)، حُوّلت بواسطة pl2pl {tool}",
            "تابع {from} اصلی `{n}` (بدون مقدار بازگشتی)، با pl2pl {tool} تبدیل شد",
        ],
        "hdr" => [
            "pl2pl {tool} で変換(最初の一歩)。TODO({tool}) の行は手で直してください。",
            "Converted by pl2pl {tool} (first step). Fix the TODO({tool}) lines by hand.",
            "由 pl2pl {tool} 转换(第一步)。请手动修正 TODO({tool}) 的行。",
            "由 pl2pl {tool} 轉換(第一步)。請手動修正 TODO({tool}) 的行。",
            "pl2pl {tool}로 변환(첫 단계). TODO({tool}) 줄은 직접 고치세요.",
            "Mit pl2pl {tool} umgesetzt (erster Schritt). TODO({tool})-Zeilen bitte von Hand korrigieren.",
            "Converti par pl2pl {tool} (première étape). Corrigez à la main les lignes TODO({tool}).",
            "Convertido con pl2pl {tool} (primer paso). Corrija a mano las líneas TODO({tool}).",
            "Convertido com pl2pl {tool} (primeiro passo). Corrija à mão as linhas TODO({tool}).",
            "Преобразовано pl2pl {tool} (первый шаг). Строки TODO({tool}) исправьте вручную.",
            "Convertito con pl2pl {tool} (primo passo). Correggi a mano le righe TODO({tool}).",
            "Omgezet met pl2pl {tool} (eerste stap). Corrigeer de TODO({tool})-regels met de hand.",
            "Przekonwertowano przez pl2pl {tool} (pierwszy krok). Wiersze TODO({tool}) popraw ręcznie.",
            "pl2pl {tool} ile dönüştürüldü (ilk adım). TODO({tool}) satırlarını elle düzeltin.",
            "Được pl2pl {tool} chuyển đổi (bước đầu). Hãy sửa tay các dòng TODO({tool}).",
            "แปลงด้วย pl2pl {tool} (ขั้นแรก) โปรดแก้บรรทัด TODO({tool}) ด้วยมือ",
            "Dikonversi oleh pl2pl {tool} (langkah pertama). Perbaiki baris TODO({tool}) secara manual.",
            "pl2pl {tool} द्वारा रूपांतरित (पहला कदम)। TODO({tool}) वाली पंक्तियाँ हाथ से ठीक करें।",
            "Konverterad med pl2pl {tool} (första steget). Rätta TODO({tool})-raderna för hand.",
            "Перетворено pl2pl {tool} (перший крок). Рядки TODO({tool}) виправте вручну.",
            "Převedeno pomocí pl2pl {tool} (první krok). Řádky TODO({tool}) opravte ručně.",
            "Μετατράπηκε με pl2pl {tool} (πρώτο βήμα). Διορθώστε χειροκίνητα τις γραμμές TODO({tool}).",
            "حُوّل بواسطة pl2pl {tool} (الخطوة الأولى). صحّح أسطر TODO({tool}) يدويًا.",
            "با pl2pl {tool} تبدیل شد (گام اول). خط‌های TODO({tool}) را دستی اصلاح کنید.",
        ],
        "note_heap" => [
            "ヒープ確保。使い終わったら free(解放しないとメモリが残る)",
            "heap allocation: free it when done (otherwise the memory leaks)",
            "堆分配:用完后必须 free(否则内存泄漏)",
            "堆積配置:用完後必須 free(否則記憶體洩漏)",
            "힙 할당: 다 쓰면 free 해야 함(안 하면 메모리 누수)",
            "Heap-Allokation: nach Gebrauch freigeben (sonst Speicherleck)",
            "allocation sur le tas : à libérer avec free après usage (sinon fuite mémoire)",
            "asignación en el heap: liberar con free al terminar (si no, fuga de memoria)",
            "alocação no heap: liberar com free ao terminar (senão há vazamento de memória)",
            "выделение в куче: освободите через free после использования (иначе утечка памяти)",
            "allocazione sull'heap: liberare con free a fine uso (altrimenti perdita di memoria)",
            "heaptoewijzing: na gebruik vrijgeven met free (anders geheugenlek)",
            "alokacja na stercie: zwolnij przez free po użyciu (inaczej wyciek pamięci)",
            "yığın ayırma: işiniz bitince free edin (aksi halde bellek sızar)",
            "cấp phát trên heap: dùng xong phải free (nếu không sẽ rò rỉ bộ nhớ)",
            "จัดสรรบนฮีป: ใช้เสร็จต้อง free (ไม่เช่นนั้นหน่วยความจำรั่ว)",
            "alokasi heap: lepaskan dengan free setelah selesai (jika tidak memori bocor)",
            "हीप आवंटन: उपयोग के बाद free करें (वरना मेमोरी लीक होगी)",
            "heapallokering: frigör med free när du är klar (annars läcker minnet)",
            "виділення в купі: звільніть через free після використання (інакше витік пам'яті)",
            "alokace na haldě: po použití uvolněte pomocí free (jinak unikne paměť)",
            "δέσμευση στο heap: αποδεσμεύστε με free όταν τελειώσετε (αλλιώς διαρροή μνήμης)",
            "تخصيص في الكومة: حرّره بـ free عند الانتهاء (وإلا حدث تسرّب ذاكرة)",
            "تخصیص در هیپ: پس از استفاده با free آزاد کنید (وگرنه نشت حافظه رخ می‌دهد)",
        ],
        "note_ptr" => [
            "ポインター演算。範囲は検査されない(はみ出さないよう注意)",
            "pointer arithmetic: bounds are not checked (stay in range)",
            "指针运算:不检查边界(注意不要越界)",
            "指標運算:不檢查邊界(注意不要越界)",
            "포인터 연산: 범위를 검사하지 않음(벗어나지 않게 주의)",
            "Zeigerarithmetik: Grenzen werden nicht geprüft (im Bereich bleiben)",
            "arithmétique de pointeurs : les bornes ne sont pas vérifiées (rester dans la plage)",
            "aritmética de punteros: no se comprueban los límites (no salirse del rango)",
            "aritmética de ponteiros: os limites não são verificados (não ultrapasse o intervalo)",
            "арифметика указателей: границы не проверяются (не выходите за диапазон)",
            "aritmetica dei puntatori: i limiti non sono controllati (restare nell'intervallo)",
            "pointerrekenen: grenzen worden niet gecontroleerd (binnen bereik blijven)",
            "arytmetyka wskaźników: granice nie są sprawdzane (nie wychodź poza zakres)",
            "işaretçi aritmetiği: sınırlar denetlenmez (aralığın dışına çıkmayın)",
            "phép tính con trỏ: không kiểm tra phạm vi (đừng vượt quá giới hạn)",
            "การคำนวณตัวชี้: ไม่ตรวจสอบขอบเขต (ระวังอย่าเกินช่วง)",
            "aritmetika pointer: batas tidak diperiksa (jangan keluar rentang)",
            "पॉइंटर अंकगणित: सीमा की जाँच नहीं होती (सीमा के भीतर रहें)",
            "pekararitmetik: gränser kontrolleras inte (håll dig inom intervallet)",
            "арифметика вказівників: межі не перевіряються (не виходьте за діапазон)",
            "aritmetika ukazatelů: meze se nekontrolují (nevycházejte z rozsahu)",
            "αριθμητική δεικτών: τα όρια δεν ελέγχονται (μείνετε εντός εύρους)",
            "حساب المؤشرات: لا يُتحقق من الحدود (ابقَ ضمن النطاق)",
            "حساب اشاره‌گر: محدوده بررسی نمی‌شود (از محدوده خارج نشوید)",
        ],
        "note_global" => [
            "グローバル変数(static mut)。読み書きは unsafe。スレッドから同時に触らない",
            "global variable (static mut): access needs unsafe; do not touch it from several threads at once",
            "全局变量(static mut):读写需要 unsafe;不要在多个线程中同时访问",
            "全域變數(static mut):讀寫需要 unsafe;不要在多個執行緒中同時存取",
            "전역 변수(static mut): 읽기/쓰기에 unsafe 필요; 여러 스레드에서 동시에 접근 금지",
            "globale Variable (static mut): Zugriff nur mit unsafe; nicht gleichzeitig aus mehreren Threads",
            "variable globale (static mut) : accès via unsafe ; pas d'accès simultané depuis plusieurs threads",
            "variable global (static mut): acceso con unsafe; no acceder desde varios hilos a la vez",
            "variável global (static mut): acesso com unsafe; não acessar de várias threads ao mesmo tempo",
            "глобальная переменная (static mut): доступ только через unsafe; не обращайтесь из нескольких потоков одновременно",
            "variabile globale (static mut): accesso con unsafe; non da più thread contemporaneamente",
            "globale variabele (static mut): toegang vereist unsafe; niet tegelijk vanuit meerdere threads",
            "zmienna globalna (static mut): dostęp wymaga unsafe; nie używaj z wielu wątków naraz",
            "genel değişken (static mut): erişim unsafe gerektirir; birden çok iş parçacığından aynı anda erişmeyin",
            "biến toàn cục (static mut): truy cập cần unsafe; đừng truy cập đồng thời từ nhiều luồng",
            "ตัวแปรส่วนกลาง (static mut): การเข้าถึงต้องใช้ unsafe ห้ามเข้าถึงพร้อมกันจากหลายเธรด",
            "variabel global (static mut): akses memerlukan unsafe; jangan akses dari banyak thread sekaligus",
            "वैश्विक चर (static mut): पहुँच के लिए unsafe चाहिए; कई थ्रेड से एक साथ न छुएँ",
            "global variabel (static mut): åtkomst kräver unsafe; rör den inte från flera trådar samtidigt",
            "глобальна змінна (static mut): доступ лише через unsafe; не звертайтеся з кількох потоків одночасно",
            "globální proměnná (static mut): přístup vyžaduje unsafe; nepřistupujte z více vláken současně",
            "καθολική μεταβλητή (static mut): η πρόσβαση απαιτεί unsafe· μην την αγγίζετε από πολλά νήματα ταυτόχρονα",
            "متغير عام (static mut): الوصول يتطلب unsafe؛ لا تصل إليه من عدة خيوط في الوقت نفسه",
            "متغیر سراسری (static mut): دسترسی نیازمند unsafe است؛ هم‌زمان از چند نخ به آن دست نزنید",
        ],
        _ => return "",
    };
    let i = LANGS.iter().position(|l| *l == lang).unwrap_or(1);
    row[i]
}

/// 選んだ言語の文を ` / ` でつないで返す。`{名前}` は `vars` の値に置き換える。
pub fn cm(key: &str, vars: &[(&str, &str)]) -> String {
    let langs = SEL.with(|s| s.borrow().clone());
    let mut parts: Vec<String> = vec![];
    for l in &langs {
        let mut t = text(key, l).to_string();
        for (k, v) in vars {
            t = t.replace(&format!("{{{k}}}"), v);
        }
        // コメントを壊さない(`*/` を含めない)
        let t = t.replace("*/", "* /");
        if !t.is_empty() && !parts.contains(&t) {
            parts.push(t);
        }
    }
    parts.join(" / ")
}

/// Fortran 用: 1行 132 桁の制限があるので、言語ごとに別の `! ` 行へ分ける(`indent` は行頭の空白)。
pub fn cm_f(key: &str, vars: &[(&str, &str)], indent: &str) -> String {
    cm(key, vars).replace(" / ", &format!("\n{indent}! "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_ja_and_en() {
        let t = cm(
            "fn_from",
            &[("from", "Rust"), ("n", "f"), ("tool", "rust2c")],
        );
        assert_eq!(t, "元の Rust の関数 `f`。pl2pl rust2c で変換 / Original Rust function `f`, converted by pl2pl rust2c");
    }

    #[test]
    fn all_languages_have_every_key() {
        for key in [
            "unsafe_reason",
            "c_fn_doc",
            "fn_from",
            "fn_from_void",
            "hdr",
            "note_heap",
            "note_ptr",
            "note_global",
        ] {
            for l in LANGS {
                assert!(!text(key, l).is_empty(), "{key} {l}");
            }
        }
        set_lang("ar,fa,ko,de,fr");
        let t = cm("unsafe_reason", &[]);
        assert!(
            t.contains("السبب")
                && t.contains("دلیل")
                && t.contains("원래 C")
                && t.contains("Grund"),
            "{t}"
        );
        assert!(!t.contains("raison"), "5つ目は無視: {t}");
        set_lang("en");
        assert!(!cm("unsafe_reason", &[]).contains(" / "));
        set_lang("en,fr");
        assert!(cm("unsafe_reason", &[]).contains("raison"));
        set_lang("ja,en");
    }

    #[test]
    fn unknown_code_keeps_default() {
        set_lang("xx");
        assert!(cm("unsafe_reason", &[]).contains("pointer operation"));
    }
}
