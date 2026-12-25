/* The 22 engines, from the table in Kidoku's README (0.2.1): what the app prints, name, what gets translated, menu images, worth knowing */
window.ENGINES = [
 ["renpy", "Ren'Py", "Dialogue, choices and interface text", "Buttons and labels on plain backgrounds, and text over artwork if you turn it on", "The game starts briefly so its script can be read"],
 ["unity", "Unity", "String tables, or Yarn Spinner lines, on-screen text, the game's own lists and text in its code", "Yarn Spinner games: text over artwork if you turn it on", "Games that use Unity's Localization package or Yarn Spinner only"],
 ["liarsoft", "Liar-soft", "Script and menus", "Yes", "Speakers come from the name plates, read by the text reader or an image model, and the plates are repainted in English. The engine patch needs a build with the same byte pattern"],
 ["rpgmaker-mv/mz", "RPG Maker MV/MZ", "Messages, choices, database, menu terms and plugin text", "Short images, encrypted ones too", "Other plugin settings stay Japanese until they're listed"],
 ["malie", "Malie", "Messages and names", "Not yet", "The key is found in the game's program. Older LIBU archives work too"],
 ["siglusengine", "SiglusEngine", "Messages, names, choices, the right-click menu and dialogs", "System pictures (g00)", "The key is worked out from the game's own scenes"],
 ["qlie", "QLIE", "Story text, names and choices", "Not yet", "FilePackVer3.1 packs only"],
 ["wolf-rpg", "Wolf RPG Editor", "Messages, choices, picture text and databases", "Not yet", "Old archives only"],
 ["reallive", "RealLive", "Messages, names, choices, the right-click menu and dialogs", "Its window buttons are already English", "Compilers 10002, 110002 and 1110002"],
 ["catsystem2", "CatSystem2", "Messages, names and choices", "Not yet", "The passphrase is read from the game's program"],
 ["majiro", "Majiro", "Messages, names and choices", "Not yet", "ArcV3 archives only"],
 ["yu-ris", "YU-RIS", "Messages, names and choices", "Not yet", "The engine wraps lines itself, and may cut words"],
 ["bgi", "BGI/Ethornell", "Messages, names, menus and dialogs", "Labels and buttons on menu screens", "ARC20 and older PackFile archives, encrypted files too"],
 ["advhd", "AdvHD", "Messages, names, choices, phone messages and the settings screen's sample lines", "Not yet", "Shift-JIS scripts only"],
 ["kirikiri", "KiriKiri", "Messages, shown tag values, and menus and dialogs in .tjs files", "Not yet", ".ks scripts. Encrypted archives work when the guidebook lists their encryption"],
 ["artemis", "Artemis", "Messages, names, choices and pop-ups", "Labels on plain backgrounds, and drawn names", "Version 6 and 8 archives with .iet scripts only"],
 ["softpal", "Softpal", "Messages, names and choices", "Not yet", "Sv20 scripts only"],
 ["fvp", "FVP", "Messages, names and other text the script passes around", "Not yet", "Strings it only compares stay Japanese"],
 ["rpgmaker-xp/vx/ace", "RPG Maker XP/VX/Ace", "Messages, choices, database, menu terms and text the scripts plainly show", "Not yet", "Script text is only changed where it's plainly shown on screen"],
 ["rpgmaker-2000/2003", "RPG Maker 2000/2003", "Messages, choices, database and menu terms", "Not yet", "Long messages go on to a new page"],
 ["tyranoscript", "TyranoScript", "Scenes, names, buttons and the engine's own prompts, in a folder, app.asar or the exe", "Not yet", "Other text in the game's .js and HTML stays Japanese"],
 ["nscripter", "NScripter", "Messages, choices and menus", "Not yet", "Old saves won't line up with the new script"]
];

/* The same in Japanese, for the page as it arrives */
window.ENGINES_JA = {
 "Dialogue, choices and interface text": "会話、選択肢、画面の文字", "Buttons and labels on plain backgrounds, and text over artwork if you turn it on": "無地の上のボタンと文字。設定すれば、絵の上の文字も", "The game starts briefly so its script can be read": "シナリオを読むため、ゲームが少しだけ起動します",
 "String tables, or Yarn Spinner lines, on-screen text, the game's own lists and text in its code": "文字列テーブル。またはYarn Spinnerの文、画面の文字、ゲーム内のリストとコード内の文字", "Yarn Spinner games: text over artwork if you turn it on": "Yarn Spinnerのゲームは、設定すれば絵の上の文字も", "Games that use Unity's Localization package or Yarn Spinner only": "UnityのLocalizationかYarn Spinnerを使うゲームだけです",
 "Script and menus": "シナリオとメニュー", "Yes": "対応", "Speakers come from the name plates, read by the text reader or an image model, and the plates are repainted in English. The engine patch needs a build with the same byte pattern": "話し手は名札の絵から読み取り、名札も英語に描き直します。エンジンの修正には、同じバイト列のビルドが必要です",
 "Messages, choices, database, menu terms and plugin text": "メッセージ、選択肢、データベース、メニュー用語、プラグインの文字", "Short images, encrypted ones too": "短い文字の画像。暗号化されたものも", "Other plugin settings stay Japanese until they're listed": "ほかのプラグイン設定は、一覧に加えるまで日本語のままです",
 "Messages and names": "メッセージと名前", "Not yet": "まだ対応していません", "The key is found in the game's program. Older LIBU archives work too": "鍵はゲームのプログラムから見つけます。古いLIBU形式も読めます",
 "Messages, names, choices, the right-click menu and dialogs": "メッセージ、名前、選択肢、右クリックメニュー、ダイアログ", "System pictures (g00)": "システム画像（g00）", "The key is worked out from the game's own scenes": "鍵はゲームのシーンから割り出します",
 "Story text, names and choices": "本文、名前、選択肢", "FilePackVer3.1 packs only": "FilePackVer3.1だけです", "Messages, choices, picture text and databases": "メッセージ、選択肢、ピクチャの文字、データベース", "Old archives only": "古い形式だけです",
 "Its window buttons are already English": "ウィンドウのボタンは、もともと英語です", "Compilers 10002, 110002 and 1110002": "コンパイラ10002、110002、1110002に対応", "Messages, names and choices": "メッセージ、名前、選択肢", "The passphrase is read from the game's program": "パスフレーズはゲームのプログラムから読みます",
 "ArcV3 archives only": "ArcV3形式だけです", "The engine wraps lines itself, and may cut words": "折り返しはエンジンが行うので、単語が途中で切れることがあります", "Messages, names, menus and dialogs": "メッセージ、名前、メニュー、ダイアログ", "Labels and buttons on menu screens": "メニュー画面の文字とボタン", "ARC20 and older PackFile archives, encrypted files too": "ARC20と古いPackFile形式。暗号化されたものも",
 "Messages, names, choices, phone messages and the settings screen's sample lines": "メッセージ、名前、選択肢、携帯のメール、設定画面の見本の文", "Shift-JIS scripts only": "Shift-JISのスクリプトだけです", "Messages, shown tag values, and menus and dialogs in .tjs files": "メッセージ、画面に出るタグの値、.tjsのメニューとダイアログ", ".ks scripts. Encrypted archives work when the guidebook lists their encryption": ".ksのスクリプト。暗号化された形式は、ガイドにあるものなら読めます",
 "Messages, names, choices and pop-ups": "メッセージ、名前、選択肢、ポップアップ", "Labels on plain backgrounds, and drawn names": "無地の上の文字と、絵になった名前", "Version 6 and 8 archives with .iet scripts only": ".ietを使うバージョン6と8だけです", "Sv20 scripts only": "Sv20だけです",
 "Messages, names and other text the script passes around": "メッセージ、名前、スクリプトが受け渡す文字", "Strings it only compares stay Japanese": "比べるだけの文字列は日本語のままです", "Messages, choices, database, menu terms and text the scripts plainly show": "メッセージ、選択肢、データベース、メニュー用語、スクリプトが画面に出す文字", "Script text is only changed where it's plainly shown on screen": "スクリプトの文字は、画面に出ると分かるものだけ変えます",
 "Messages, choices, database and menu terms": "メッセージ、選択肢、データベース、メニュー用語", "Long messages go on to a new page": "長いメッセージは、次のページに続きます", "Scenes, names, buttons and the engine's own prompts, in a folder, app.asar or the exe": "シーン、名前、ボタン、エンジンの確認画面。フォルダーでも、app.asarでも、exeでも", "Other text in the game's .js and HTML stays Japanese": ".jsとHTMLのほかの文字は日本語のままです",
 "Messages, choices and menus": "メッセージ、選択肢、メニュー", "Old saves won't line up with the new script": "古いセーブデータは、新しいシナリオと合わなくなります"
};
