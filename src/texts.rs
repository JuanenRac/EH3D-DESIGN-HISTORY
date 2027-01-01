// =============================================================================
// EH3D-DESIGN-HISTORY - src/texts.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the command line says, in the eight languages of the suite (English, Spanish, German, French, Italian, Japanese, Chinese and European Portuguese).
//! Codes, identities of objects, kinds of operation and the history itself are data and never change with the language.

pub use eh3d_i18n::{fill, Lang};

/// One text in the eight languages, in the order of [`Lang::ALL`].
pub type Text = [&'static str; 8];

macro_rules! texts {
    ($($(#[$doc:meta])* $name:ident = $value:expr;)*) => {
        $( $(#[$doc])* pub const $name: Text = $value; )*
        /// Every text, for the test of the table.
        pub const TABLE: &[Text] = &[$($name),*];
    };
}

texts! {
    /// The usage of the command line.
    USAGE = [
        "eh3d-design-history [--config FILE] [--lang CODE] <command>\n\n  check <history.json>                     verify the chain of operations, the states and the references to deleted objects\n  check <history.json> --expect-last HASH\n  log <history.json>                       print the operations, oldest first\n  compare <a.json> <b.json>                print where two histories separate and what each did afterwards\n  diff <before|-> <after>                  print what differs between two revisions of a project (.eh3d or .phoenixproj); - is nothing\n  record <before|-> <after> [--history FILE] [--name STATE] [--out FILE]\n                                           add to a history the operations that took one revision to the other (the result is printed, or written to a new file)\n  between <history.json> <from> <to>       print what changed between two named states (or numbers of operation) of a history\n\nLanguages: en es de fr it ja zh pt. Exit codes: 0 nothing found or equal, 1 findings or different, 2 unusable input.\n",
        "eh3d-design-history [--config ARCHIVO] [--lang CODIGO] <orden>\n\n  check <historial.json>                   comprueba la cadena de operaciones, los estados y las referencias a objetos borrados\n  check <historial.json> --expect-last HASH\n  log <historial.json>                     muestra las operaciones, la más antigua primero\n  compare <a.json> <b.json>                muestra dónde se separan dos historiales y qué hizo cada uno después\n  diff <antes|-> <después>                 muestra qué cambia entre dos revisiones de un proyecto (.eh3d o .phoenixproj); - es nada\n  record <antes|-> <después> [--history ARCHIVO] [--name ESTADO] [--out ARCHIVO]\n                                           añade a un historial las operaciones que llevan una revisión a la otra (se imprime o se escribe en un archivo nuevo)\n  between <historial.json> <desde> <hasta> muestra qué cambió entre dos estados con nombre (o números de operación) de un historial\n\nIdiomas: en es de fr it ja zh pt. Códigos de salida: 0 nada o igual, 1 hallazgos o diferencias, 2 entrada inutilizable.\n",
        "eh3d-design-history [--config DATEI] [--lang CODE] <Befehl>\n\n  check <verlauf.json>                     prüft die Kette der Operationen, die Stände und Verweise auf gelöschte Objekte\n  check <verlauf.json> --expect-last HASH\n  log <verlauf.json>                       gibt die Operationen aus, die älteste zuerst\n  compare <a.json> <b.json>                zeigt, wo zwei Verläufe auseinandergehen und was jeder danach tat\n  diff <vorher|-> <nachher>                zeigt die Unterschiede zweier Revisionen eines Projekts (.eh3d oder .phoenixproj); - ist nichts\n  record <vorher|-> <nachher> [--history DATEI] [--name STAND] [--out DATEI]\n                                           fügt einem Verlauf die Operationen zwischen zwei Revisionen an (Ausgabe oder neue Datei)\n  between <verlauf.json> <von> <bis>       zeigt, was sich zwischen zwei benannten Ständen (oder Operationsnummern) geändert hat\n\nSprachen: en es de fr it ja zh pt. Exit-Codes: 0 nichts gefunden oder gleich, 1 Befunde oder Unterschiede, 2 unbrauchbare Eingabe.\n",
        "eh3d-design-history [--config FICHIER] [--lang CODE] <commande>\n\n  check <historique.json>                  vérifie la chaîne des opérations, les états et les références à des objets supprimés\n  check <historique.json> --expect-last HASH\n  log <historique.json>                    affiche les opérations, la plus ancienne d'abord\n  compare <a.json> <b.json>                montre où deux historiques se séparent et ce que chacun a fait ensuite\n  diff <avant|-> <après>                   montre les différences entre deux révisions d'un projet (.eh3d ou .phoenixproj) ; - signifie rien\n  record <avant|-> <après> [--history FICHIER] [--name ÉTAT] [--out FICHIER]\n                                           ajoute à un historique les opérations d'une révision à l'autre (affiché ou écrit dans un nouveau fichier)\n  between <historique.json> <de> <à>       montre ce qui a changé entre deux états nommés (ou numéros d'opération) d'un historique\n\nLangues : en es de fr it ja zh pt. Codes de sortie : 0 rien ou égal, 1 constats ou différences, 2 entrée inutilisable.\n",
        "eh3d-design-history [--config FILE] [--lang CODICE] <comando>\n\n  check <cronologia.json>                  verifica la catena delle operazioni, gli stati e i riferimenti a oggetti eliminati\n  check <cronologia.json> --expect-last HASH\n  log <cronologia.json>                    stampa le operazioni, dalla più vecchia\n  compare <a.json> <b.json>                mostra dove due cronologie si separano e cosa ha fatto ciascuna dopo\n  diff <prima|-> <dopo>                    mostra le differenze tra due revisioni di un progetto (.eh3d o .phoenixproj); - è niente\n  record <prima|-> <dopo> [--history FILE] [--name STATO] [--out FILE]\n                                           aggiunge a una cronologia le operazioni da una revisione all'altra (stampata o scritta in un file nuovo)\n  between <cronologia.json> <da> <a>       mostra cosa è cambiato tra due stati con nome (o numeri di operazione) di una cronologia\n\nLingue: en es de fr it ja zh pt. Codici di uscita: 0 nulla o uguale, 1 rilievi o differenze, 2 input inutilizzabile.\n",
        "eh3d-design-history [--config ファイル] [--lang コード] <コマンド>\n\n  check <history.json>                     操作の連鎖、状態、削除済みオブジェクトへの参照を検査する\n  check <history.json> --expect-last HASH\n  log <history.json>                       操作を古い順に表示する\n  compare <a.json> <b.json>                2つの履歴が分かれる位置と、その後の操作を表示する\n  diff <変更前|-> <変更後>                 プロジェクト（.eh3d または .phoenixproj）の2つの版の違いを表示する。- は空\n  record <変更前|-> <変更後> [--history ファイル] [--name 状態名] [--out ファイル]\n                                           一方の版から他方への操作を履歴に追加する（表示するか新しいファイルに書く）\n  between <history.json> <開始> <終了>     履歴の2つの名前付き状態（または操作番号）の間の変更を表示する\n\n言語: en es de fr it ja zh pt。終了コード: 0 問題なし・同一、1 指摘・差異あり、2 使えない入力。\n",
        "eh3d-design-history [--config 文件] [--lang 代码] <命令>\n\n  check <history.json>                     检查操作链、状态以及对已删除对象的引用\n  check <history.json> --expect-last HASH\n  log <history.json>                       按从旧到新打印操作\n  compare <a.json> <b.json>                显示两段历史在何处分开以及之后各自做了什么\n  diff <之前|-> <之后>                     显示项目（.eh3d 或 .phoenixproj）两个版本的差异；- 表示空\n  record <之前|-> <之后> [--history 文件] [--name 状态名] [--out 文件]\n                                           将两个版本之间的操作加入历史（打印或写入新文件）\n  between <history.json> <从> <到>         显示历史中两个命名状态（或操作序号）之间的变化\n\n语言：en es de fr it ja zh pt。退出码：0 无问题或相同，1 有发现或差异，2 输入无法使用。\n",
        "eh3d-design-history [--config FICHEIRO] [--lang CÓDIGO] <comando>\n\n  check <historico.json>                   verifica a cadeia de operações, os estados e as referências a objetos apagados\n  check <historico.json> --expect-last HASH\n  log <historico.json>                     mostra as operações, a mais antiga primeiro\n  compare <a.json> <b.json>                mostra onde dois históricos se separam e o que cada um fez depois\n  diff <antes|-> <depois>                  mostra o que difere entre duas revisões de um projeto (.eh3d ou .phoenixproj); - é nada\n  record <antes|-> <depois> [--history FICHEIRO] [--name ESTADO] [--out FICHEIRO]\n                                           acrescenta a um histórico as operações de uma revisão para a outra (impresso ou escrito num ficheiro novo)\n  between <historico.json> <de> <até>      mostra o que mudou entre dois estados com nome (ou números de operação) de um histórico\n\nIdiomas: en es de fr it ja zh pt. Códigos de saída: 0 nada ou igual, 1 constatações ou diferenças, 2 entrada inutilizável.\n",
    ];
    /// Before an error message.
    ERROR = ["error: {0}", "error: {0}", "Fehler: {0}", "erreur : {0}", "errore: {0}", "エラー: {0}", "错误：{0}", "erro: {0}"];
    /// The result could not be written.
    NOT_WRITTEN = ["the result could not be written: {0}", "no se pudo escribir el resultado: {0}", "das Ergebnis konnte nicht geschrieben werden: {0}", "le résultat n'a pas pu être écrit : {0}", "impossibile scrivere il risultato: {0}", "結果を書き込めませんでした: {0}", "无法写出结果：{0}", "não foi possível escrever o resultado: {0}"];
    /// Count of operations and findings.
    SUMMARY_CHECK = ["# {0} operations, {1} findings", "# {0} operaciones, {1} hallazgos", "# {0} Operationen, {1} Befunde", "# {0} opérations, {1} constats", "# {0} operazioni, {1} rilievi", "# 操作 {0} 件、指摘 {1} 件", "# {0} 个操作，{1} 条发现", "# {0} operações, {1} constatações"];
    /// The place of an operation whose number is wrong.
    POSITION = [" (position {0})", " (posición {0})", " (Position {0})", " (position {0})", " (posizione {0})", "（位置 {0}）", "（位置 {0}）", " (posição {0})"];
    /// The number of an operation is wrong.
    F_NUMBER = ["the number should be {0}", "el número debería ser {0}", "die Nummer sollte {0} sein", "le numéro devrait être {0}", "il numero dovrebbe essere {0}", "番号は {0} のはずです", "编号应为 {0}", "o número devia ser {0}"];
    /// The link to the previous operation does not hold.
    F_PARENT = ["does not follow the previous operation", "no sigue a la operación anterior", "folgt nicht auf die vorige Operation", "ne suit pas l'opération précédente", "non segue l'operazione precedente", "直前の操作につながっていません", "与上一个操作不衔接", "não segue a operação anterior"];
    /// The hash does not hold.
    F_HASH = ["the content does not match its hash", "el contenido no coincide con su huella", "der Inhalt passt nicht zu seinem Hash", "le contenu ne correspond pas à son empreinte", "il contenuto non corrisponde al suo hash", "内容がハッシュと一致しません", "内容与其哈希不符", "o conteúdo não corresponde ao seu hash"];
    /// No kind or no object.
    F_ENTRY = ["an operation needs a kind and an object", "una operación necesita un tipo y un objeto", "eine Operation braucht eine Art und ein Objekt", "une opération a besoin d'un type et d'un objet", "un'operazione richiede un tipo e un oggetto", "操作には種類とオブジェクトが必要です", "操作需要类型和对象", "uma operação precisa de um tipo e de um objeto"];
    /// The last operation is not the one that was expected.
    F_LAST = ["the last operation does not have the expected hash `{0}`: operations were cut off or the chain was built again", "la última operación no tiene la huella esperada `{0}`: se quitaron operaciones del final o se rehízo la cadena", "die letzte Operation hat nicht den erwarteten Hash `{0}`: Operationen wurden abgeschnitten oder die Kette neu aufgebaut", "la dernière opération n'a pas l'empreinte attendue `{0}` : des opérations ont été retirées ou la chaîne a été reconstruite", "l'ultima operazione non ha l'hash atteso `{0}`: sono state tagliate operazioni o la catena è stata ricostruita", "最後の操作が期待したハッシュ `{0}` ではありません。末尾が削除されたか、連鎖が作り直されています", "最后一个操作的哈希不是预期的 `{0}`：末尾操作被删除或链条被重建", "a última operação não tem o hash esperado `{0}`: foram cortadas operações ou a cadeia foi refeita"];
    /// A record of a branch that differs and is not recorded.
    W_RECORD = ["warning: the record of branch {0} (program version, dependencies, seal or signature) differs; it is not compared field by field and no operation records it", "aviso: la ficha de la rama {0} (versión del programa, dependencias, sello o firma) es distinta; no se compara campo a campo y ninguna operación la anota", "Warnung: der Datensatz des Zweigs {0} (Programmversion, Abhängigkeiten, Siegel oder Signatur) weicht ab; er wird nicht feldweise verglichen und keine Operation hält ihn fest", "avertissement : la fiche de la branche {0} (version du programme, dépendances, sceau ou signature) diffère ; elle n'est pas comparée champ par champ et aucune opération ne la note", "avviso: la scheda del ramo {0} (versione del programma, dipendenze, sigillo o firma) è diversa; non è confrontata campo per campo e nessuna operazione la registra", "警告: ブランチ {0} の記録（プログラムのバージョン、依存関係、封印、署名）が異なります。項目ごとの比較は行わず、操作にも記録しません", "警告：分支 {0} 的记录（程序版本、依赖、封条或签名）不同；不逐项比较，也不记入任何操作", "aviso: o registo do ramo {0} (versão do programa, dependências, selo ou assinatura) difere; não é comparado campo a campo e nenhuma operação o anota"];
    /// A deleted object is referred to.
    F_DELETED = ["refers to `{0}`, which an earlier operation deleted", "se refiere a `{0}`, que una operación anterior borró", "verweist auf `{0}`, das eine frühere Operation gelöscht hat", "fait référence à `{0}`, supprimé par une opération précédente", "si riferisce a `{0}`, eliminato da un'operazione precedente", "以前の操作で削除された `{0}` を参照しています", "引用了已被先前操作删除的 `{0}`", "refere `{0}`, que uma operação anterior apagou"];
    /// A state without a name.
    F_STATE_NAME = ["a named state has an empty name", "un estado con nombre tiene el nombre vacío", "ein benannter Stand hat einen leeren Namen", "un état nommé a un nom vide", "uno stato con nome ha il nome vuoto", "名前付き状態の名前が空です", "命名状态的名称为空", "um estado com nome tem o nome vazio"];
    /// A state that points nowhere.
    F_STATE_POINT = ["the state `{0}` points to an operation that is not in the history", "el estado `{0}` apunta a una operación que no está en el historial", "der Stand `{0}` zeigt auf eine Operation, die nicht im Verlauf ist", "l'état `{0}` désigne une opération absente de l'historique", "lo stato `{0}` indica un'operazione che non è nella cronologia", "状態 `{0}` は履歴にない操作を指しています", "状态 `{0}` 指向历史中不存在的操作", "o estado `{0}` aponta para uma operação que não está no histórico"];
    /// Operations in common.
    COMMON_OPS = ["common {0}", "comunes {0}", "gemeinsam {0}", "communes {0}", "comuni {0}", "共通 {0}", "共同 {0}", "comuns {0}"];
    /// Only in the first history.
    ONLY_FIRST = ["only first: {0}", "solo en el primero: {0}", "nur im ersten: {0}", "seulement dans le premier : {0}", "solo nel primo: {0}", "1つ目のみ: {0}", "仅第一个：{0}", "só no primeiro: {0}"];
    /// Only in the second history.
    ONLY_SECOND = ["only second: {0}", "solo en el segundo: {0}", "nur im zweiten: {0}", "seulement dans le second : {0}", "solo nel secondo: {0}", "2つ目のみ: {0}", "仅第二个：{0}", "só no segundo: {0}"];
    /// A state that differs.
    STATE_DIFFERS = ["state differs: {0}", "estado distinto: {0}", "Stand abweichend: {0}", "état différent : {0}", "stato diverso: {0}", "状態が異なります: {0}", "状态不同：{0}", "estado diferente: {0}"];
    /// An object that was added.
    D_ADDED = ["added: {0}", "añadido: {0}", "hinzugefügt: {0}", "ajouté : {0}", "aggiunto: {0}", "追加: {0}", "新增：{0}", "adicionado: {0}"];
    /// An object that was removed.
    D_REMOVED = ["removed: {0}", "quitado: {0}", "entfernt: {0}", "retiré : {0}", "rimosso: {0}", "削除: {0}", "移除：{0}", "removido: {0}"];
    /// An object that changed.
    D_CHANGED = ["changed: {0}: {1} -> {2}", "cambiado: {0}: {1} -> {2}", "geändert: {0}: {1} -> {2}", "modifié : {0} : {1} -> {2}", "modificato: {0}: {1} -> {2}", "変更: {0}: {1} -> {2}", "更改：{0}：{1} -> {2}", "alterado: {0}: {1} -> {2}"];
    /// A mechanical design of a version that is not read object by object.
    W_DESIGN_VERSION = ["warning {0}: {1}: the mechanical design of branch {2} has format version {3}, which this program does not read; it is compared as one block, not object by object", "aviso {0}: {1}: el diseño mecánico de la rama {2} tiene la versión de formato {3}, que este programa no lee; se compara como un solo bloque, no objeto por objeto", "Warnung {0}: {1}: der mechanische Entwurf des Zweigs {2} hat die Formatversion {3}, die dieses Programm nicht liest; er wird als ein Block verglichen, nicht Objekt für Objekt", "avertissement {0} : {1} : la conception mécanique de la branche {2} a la version de format {3}, que ce programme ne lit pas ; elle est comparée d'un seul bloc, pas objet par objet", "avviso {0}: {1}: il progetto meccanico del ramo {2} ha la versione di formato {3}, che questo programma non legge; è confrontato come un blocco unico, non oggetto per oggetto", "警告 {0}: {1}: ブランチ {2} の機構設計は形式バージョン {3} で、このプログラムは読み取れません。オブジェクトごとではなく全体を 1 つとして比較します", "警告 {0}：{1}：分支 {2} 的机械设计为格式版本 {3}，本程序无法读取；将其作为整体比较，而非逐个对象比较", "aviso {0}: {1}: o desenho mecânico do ramo {2} tem a versão de formato {3}, que este programa não lê; é comparado como um só bloco, não objeto a objeto"];
    /// A mechanical design whose text is not understood.
    W_DESIGN_TEXT = ["warning {0}: {1}: the text of the mechanical design of branch {2} is not understood; it is compared as one block, not object by object", "aviso {0}: {1}: no se entiende el texto del diseño mecánico de la rama {2}; se compara como un solo bloque, no objeto por objeto", "Warnung {0}: {1}: der Text des mechanischen Entwurfs des Zweigs {2} wird nicht verstanden; er wird als ein Block verglichen, nicht Objekt für Objekt", "avertissement {0} : {1} : le texte de la conception mécanique de la branche {2} n'est pas compris ; elle est comparée d'un seul bloc, pas objet par objet", "avviso {0}: {1}: il testo del progetto meccanico del ramo {2} non è compreso; è confrontato come un blocco unico, non oggetto per oggetto", "警告 {0}: {1}: ブランチ {2} の機構設計のテキストを解釈できません。オブジェクトごとではなく全体を 1 つとして比較します", "警告 {0}：{1}：无法理解分支 {2} 的机械设计文本；将其作为整体比较，而非逐个对象比较", "aviso {0}: {1}: o texto do desenho mecânico do ramo {2} não é compreendido; é comparado como um só bloco, não objeto a objeto"];
    /// A save or signature a program wrote in the log of a project.
    D_PROGRAM = ["program: {0}", "programa: {0}", "Programm: {0}", "programme : {0}", "programma: {0}", "プログラム: {0}", "程序：{0}", "programa: {0}"];
    /// How many differences.
    D_SUMMARY = ["# {0} differences", "# {0} diferencias", "# {0} Unterschiede", "# {0} différences", "# {0} differenze", "# 差異 {0} 件", "# {0} 处差异", "# {0} diferenças"];
    /// What was recorded.
    RECORDED = ["recorded {0} operations; the history holds {1}", "registradas {0} operaciones; el historial tiene {1}", "{0} Operationen erfasst; der Verlauf enthält {1}", "{0} opérations enregistrées ; l'historique en contient {1}", "registrate {0} operazioni; la cronologia ne contiene {1}", "操作を {0} 件記録しました。履歴は {1} 件です", "已记录 {0} 个操作；历史共有 {1} 个", "registadas {0} operações; o histórico tem {1}"];
    /// A configuration line that is not `key = value`.
    E_CONFIG_SYNTAX = ["configuration line {0}: expected `key = value`", "configuración, línea {0}: se esperaba `clave = valor`", "Konfiguration Zeile {0}: `Schlüssel = Wert` erwartet", "configuration ligne {0} : `clé = valeur` attendu", "configurazione riga {0}: atteso `chiave = valore`", "設定 {0} 行目: `キー = 値` の形式が必要です", "配置第 {0} 行：应为 `键 = 值`", "configuração, linha {0}: esperado `chave = valor`"];
    /// An unknown key.
    E_CONFIG_KEY = ["configuration line {0}: unknown key `{1}`", "configuración, línea {0}: clave desconocida `{1}`", "Konfiguration Zeile {0}: unbekannter Schlüssel `{1}`", "configuration ligne {0} : clé inconnue `{1}`", "configurazione riga {0}: chiave sconosciuta `{1}`", "設定 {0} 行目: 不明なキー `{1}`", "配置第 {0} 行：未知的键 `{1}`", "configuração, linha {0}: chave desconhecida `{1}`"];
    /// A bad value.
    E_CONFIG_VALUE = ["configuration line {0}: bad value for `{1}`", "configuración, línea {0}: valor no válido para `{1}`", "Konfiguration Zeile {0}: ungültiger Wert für `{1}`", "configuration ligne {0} : valeur incorrecte pour `{1}`", "configurazione riga {0}: valore non valido per `{1}`", "設定 {0} 行目: `{1}` の値が不正です", "配置第 {0} 行：`{1}` 的值无效", "configuração, linha {0}: valor inválido para `{1}`"];
    /// A history that cannot be read.
    E_JSON = ["the history file cannot be read: {0}", "no se puede leer el historial: {0}", "die Verlaufsdatei kann nicht gelesen werden: {0}", "le fichier d'historique ne peut pas être lu : {0}", "impossibile leggere la cronologia: {0}", "履歴ファイルを読み取れません: {0}", "无法读取历史文件：{0}", "não é possível ler o histórico: {0}"];
    /// A limit.
    E_TOO_LARGE = ["limit exceeded: {0}", "límite superado: {0}", "Grenze überschritten: {0}", "limite dépassée : {0}", "limite superato: {0}", "上限を超えました: {0}", "超出限制：{0}", "limite excedido: {0}"];
    /// A file that cannot be read or written.
    E_IO = ["cannot use {0}: {1}", "no se puede usar {0}: {1}", "{0} kann nicht verwendet werden: {1}", "impossible d'utiliser {0} : {1}", "impossibile usare {0}: {1}", "{0} を使用できません: {1}", "无法使用 {0}：{1}", "não é possível usar {0}: {1}"];
    /// A project that cannot be read.
    E_PROJECT = ["{0} is not a project that can be read: {1}", "{0} no es un proyecto legible: {1}", "{0} ist kein lesbares Projekt: {1}", "{0} n'est pas un projet lisible : {1}", "{0} non è un progetto leggibile: {1}", "{0} は読み取れるプロジェクトではありません: {1}", "{0} 不是可读取的项目：{1}", "{0} não é um projeto legível: {1}"];
    /// A state or number that is not there.
    E_POINT = ["no state or operation `{0}` in the history", "no hay estado ni operación `{0}` en el historial", "kein Stand und keine Operation `{0}` im Verlauf", "aucun état ni opération `{0}` dans l'historique", "nessuno stato o operazione `{0}` nella cronologia", "履歴に状態も操作 `{0}` もありません", "历史中没有状态或操作 `{0}`", "não há estado nem operação `{0}` no histórico"];
    /// A state name already used, or empty.
    E_STATE = ["the state name `{0}` is empty, already used or only digits", "el nombre de estado `{0}` está vacío, ya se usa o solo tiene cifras", "der Standname `{0}` ist leer, schon vergeben oder besteht nur aus Ziffern", "le nom d'état `{0}` est vide, déjà utilisé ou fait seulement de chiffres", "il nome di stato `{0}` è vuoto, già usato o di sole cifre", "状態名 `{0}` が空か、すでに使われているか、数字だけです", "状态名 `{0}` 为空、已被使用或仅含数字", "o nome de estado `{0}` está vazio, já é usado ou só tem algarismos"];
    /// A history with findings is not extended.
    E_BROKEN = ["the history has findings (see check), nothing is added to it", "el historial tiene hallazgos (ver check), no se le añade nada", "der Verlauf hat Befunde (siehe check), es wird nichts angefügt", "l'historique a des constats (voir check), rien n'y est ajouté", "la cronologia ha rilievi (vedi check), non si aggiunge nulla", "履歴に指摘があるため（check を参照）何も追加しません", "历史存在问题（见 check），不会追加内容", "o histórico tem constatações (ver check), nada é acrescentado"];
    /// An operation without kind or object was asked to be added.
    E_ENTRY = F_ENTRY;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_has_the_eight_languages_and_the_same_places() {
        // the last one repeats another text on purpose, so it is left out of the check for repeats
        eh3d_i18n::check_table(&TABLE[..TABLE.len() - 1]).unwrap();
    }
}
