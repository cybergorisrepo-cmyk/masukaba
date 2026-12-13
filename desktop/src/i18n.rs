//! UI text in English, Spanish, French, Portuguese (Brazil) and German.
//! Translations are first drafts; native-speaker review is welcome (see CONTRIBUTING.md).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    En,
    Es,
    Fr,
    Pt,
    De,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::En, Lang::Es, Lang::Fr, Lang::Pt, Lang::De];
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::Pt => "Português (Brasil)",
            Lang::De => "Deutsch",
        }
    }
    /// Picks the system language from the usual environment hints; English otherwise.
    pub fn detect() -> Lang {
        let v = std::env::var("LANG")
            .or_else(|_| std::env::var("LC_ALL"))
            .unwrap_or_default()
            .to_lowercase();
        Self::from_code(&v).unwrap_or_else(|| windows_ui_lang().unwrap_or(Lang::En))
    }
    fn from_code(v: &str) -> Option<Lang> {
        match v.get(..2)? {
            "es" => Some(Lang::Es),
            "fr" => Some(Lang::Fr),
            "pt" => Some(Lang::Pt),
            "de" => Some(Lang::De),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

#[cfg(windows)]
fn windows_ui_lang() -> Option<Lang> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // Primary language id is the low 10 bits.
    match unsafe { GetUserDefaultUILanguage() } & 0x3ff {
        0x0a => Some(Lang::Es),
        0x0c => Some(Lang::Fr),
        0x16 => Some(Lang::Pt),
        0x07 => Some(Lang::De),
        0x09 => Some(Lang::En),
        _ => None,
    }
}
/// Mac apps opened from Finder get no LANG, so ask the system for the user's language.
#[cfg(target_os = "macos")]
fn windows_ui_lang() -> Option<Lang> {
    let out = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
        .ok()?;
    Lang::from_code(&String::from_utf8_lossy(&out.stdout).to_lowercase())
}
#[cfg(not(any(windows, target_os = "macos")))]
fn windows_ui_lang() -> Option<Lang> {
    None
}

macro_rules! strings {
    ($($key:ident => [$en:expr, $es:expr, $fr:expr, $pt:expr, $de:expr]),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, Debug)]
        pub enum S { $($key),* }
        pub fn t(lang: Lang, s: S) -> &'static str {
            match s { $(S::$key => match lang { Lang::En => $en, Lang::Es => $es, Lang::Fr => $fr, Lang::Pt => $pt, Lang::De => $de }),* }
        }
    };
}

strings! {
    Getting_ready => ["Getting Masukaba ready…", "Preparando Masukaba…", "Préparation de Masukaba…", "Preparando o Masukaba…", "Masukaba wird vorbereitet…"],
    Tagline => ["Free QR codes that never expire", "Códigos QR gratis que nunca caducan", "Des QR codes gratuits qui n'expirent jamais", "QR codes grátis que nunca expiram", "Kostenlose QR-Codes, die nie ablaufen"],
    Tab_make => ["Make", "Crear", "Créer", "Criar", "Erstellen"],
    Tab_print => ["Print", "Imprimir", "Imprimer", "Imprimir", "Drucken"],
    Tab_codes => ["My codes", "Mis códigos", "Mes codes", "Meus códigos", "Meine Codes"],
    Settings => ["Settings", "Ajustes", "Réglages", "Ajustes", "Einstellungen"],
    Kind_link => ["Link", "Enlace", "Lien", "Link", "Link"],
    Kind_review => ["Review", "Reseña", "Avis", "Avaliação", "Bewertung"],
    Kind_wifi => ["Wi-Fi", "Wi-Fi", "Wi-Fi", "Wi-Fi", "WLAN"],
    Kind_contact => ["Contact", "Contacto", "Contact", "Contato", "Kontakt"],
    Kind_email => ["Email", "Correo", "E-mail", "E-mail", "E-Mail"],
    Kind_phone => ["Phone", "Teléfono", "Téléphone", "Telefone", "Telefon"],
    Kind_sms => ["Text message", "SMS", "SMS", "SMS", "SMS"],
    Kind_text => ["Plain text", "Texto", "Texte", "Texto", "Text"],
    F_url => ["Web address", "Dirección web", "Adresse web", "Endereço web", "Webadresse"],
    F_review_url => ["Your review link (Google, Yelp…)", "Tu enlace de reseñas (Google, Yelp…)", "Votre lien d'avis (Google, Yelp…)", "Seu link de avaliações (Google, Yelp…)", "Ihr Bewertungslink (Google, Yelp…)"],
    F_ssid => ["Network name", "Nombre de la red", "Nom du réseau", "Nome da rede", "Netzwerkname"],
    F_password => ["Password", "Contraseña", "Mot de passe", "Senha", "Passwort"],
    F_security => ["Security", "Seguridad", "Sécurité", "Segurança", "Sicherheit"],
    F_open => ["None (open)", "Ninguna (abierta)", "Aucune (ouvert)", "Nenhuma (aberta)", "Keine (offen)"],
    F_hidden => ["Hidden network", "Red oculta", "Réseau masqué", "Rede oculta", "Verstecktes Netzwerk"],
    F_name => ["Name", "Nombre", "Nom", "Nome", "Name"],
    F_org => ["Business", "Negocio", "Entreprise", "Empresa", "Firma"],
    F_title => ["Job title", "Cargo", "Fonction", "Cargo", "Position"],
    F_phone => ["Phone", "Teléfono", "Téléphone", "Telefone", "Telefon"],
    F_email => ["Email", "Correo", "E-mail", "E-mail", "E-Mail"],
    F_website => ["Website", "Sitio web", "Site web", "Site", "Webseite"],
    F_address => ["Address", "Dirección", "Adresse", "Endereço", "Adresse"],
    F_note => ["Note", "Nota", "Note", "Observação", "Notiz"],
    F_to => ["Send to", "Para", "Destinataire", "Para", "An"],
    F_subject => ["Subject", "Asunto", "Objet", "Assunto", "Betreff"],
    F_body => ["Message", "Mensaje", "Message", "Mensagem", "Nachricht"],
    F_text => ["Text", "Texto", "Texte", "Texto", "Text"],
    Style => ["Style", "Estilo", "Style", "Estilo", "Stil"],
    Code_color => ["Code color", "Color del código", "Couleur du code", "Cor do código", "Code-Farbe"],
    Background => ["Background", "Fondo", "Fond", "Fundo", "Hintergrund"],
    Transparent => ["Transparent", "Transparente", "Transparent", "Transparente", "Transparent"],
    Dots => ["Dots", "Puntos", "Points", "Pontos", "Punkte"],
    Dots_square => ["Square", "Cuadrados", "Carrés", "Quadrados", "Eckig"],
    Dots_rounded => ["Rounded", "Redondeados", "Arrondis", "Arredondados", "Abgerundet"],
    Dots_circle => ["Circles", "Círculos", "Ronds", "Círculos", "Kreise"],
    Round_corners => ["Rounded corner squares", "Esquinas redondeadas", "Coins arrondis", "Cantos arredondados", "Runde Ecken"],
    Margin => ["Margin", "Margen", "Marge", "Margem", "Rand"],
    Logo => ["Logo in the middle", "Logo en el centro", "Logo au centre", "Logo no meio", "Logo in der Mitte"],
    Add_logo => ["Add logo…", "Añadir logo…", "Ajouter un logo…", "Adicionar logo…", "Logo hinzufügen…"],
    Remove => ["Remove", "Quitar", "Retirer", "Remover", "Entfernen"],
    Scans_ok => ["Scans perfectly", "Se escanea perfecto", "Se scanne parfaitement", "Escaneia perfeitamente", "Lässt sich einwandfrei scannen"],
    Scan_fail => ["This design may not scan. Try darker dots, more contrast, or no logo.", "Este diseño puede no escanearse. Prueba puntos más oscuros, más contraste o sin logo.", "Ce design risque de ne pas se scanner. Essayez des points plus foncés, plus de contraste ou sans logo.", "Este design pode não escanear. Tente pontos mais escuros, mais contraste ou sem logo.", "Dieses Design lässt sich evtl. nicht scannen. Dunklere Punkte, mehr Kontrast oder kein Logo versuchen."],
    Warn_inverted => ["Light code on dark background: some phones can't read this.", "Código claro sobre fondo oscuro: algunos teléfonos no lo leen.", "Code clair sur fond sombre : certains téléphones ne le lisent pas.", "Código claro em fundo escuro: alguns celulares não leem.", "Heller Code auf dunklem Grund: manche Handys lesen das nicht."],
    Warn_contrast => ["Low contrast. Make the code darker or the background lighter.", "Poco contraste. Oscurece el código o aclara el fondo.", "Contraste faible. Foncez le code ou éclaircissez le fond.", "Pouco contraste. Escureça o código ou clareie o fundo.", "Wenig Kontrast. Code dunkler oder Hintergrund heller machen."],
    Warn_margin => ["Small margin. Leave white space around printed codes.", "Margen pequeño. Deja espacio blanco alrededor.", "Petite marge. Laissez un espace blanc autour.", "Margem pequena. Deixe espaço branco em volta.", "Kleiner Rand. Weißen Rand um den Code lassen."],
    Save_png => ["Save PNG", "Guardar PNG", "Enregistrer PNG", "Salvar PNG", "PNG speichern"],
    Save_svg => ["Save SVG", "Guardar SVG", "Enregistrer SVG", "Salvar SVG", "SVG speichern"],
    Copy_image => ["Copy image", "Copiar imagen", "Copier l'image", "Copiar imagem", "Bild kopieren"],
    Save_to_codes => ["Save to My codes", "Guardar en Mis códigos", "Ajouter à Mes codes", "Salvar em Meus códigos", "In Meine Codes speichern"],
    Print_it => ["Print it…", "Imprimir…", "Imprimer…", "Imprimir…", "Drucken…"],
    Saved => ["Saved", "Guardado", "Enregistré", "Salvo", "Gespeichert"],
    Copied => ["Copied — paste it anywhere", "Copiado — pégalo donde quieras", "Copié — collez-le où vous voulez", "Copiado — cole onde quiser", "Kopiert — überall einfügen"],
    Fix_first => ["Fill in the details on the left to make your code.", "Completa los datos a la izquierda para crear tu código.", "Remplissez les champs à gauche pour créer votre code.", "Preencha os dados à esquerda para criar seu código.", "Felder links ausfüllen, um den Code zu erstellen."],
    E_empty => ["Please fill this in.", "Rellena este campo.", "Veuillez remplir ce champ.", "Preencha este campo.", "Bitte ausfüllen."],
    E_url => ["That doesn't look like a web address (example: yourshop.com).", "Eso no parece una dirección web (ej.: tutienda.com).", "Ce n'est pas une adresse web (ex. : votreboutique.com).", "Isso não parece um endereço web (ex.: sualoja.com).", "Das ist keine Webadresse (z. B. ihrladen.de)."],
    E_email => ["Please check the email address.", "Revisa el correo electrónico.", "Vérifiez l'adresse e-mail.", "Confira o e-mail.", "Bitte E-Mail-Adresse prüfen."],
    E_phone => ["Please check the phone number.", "Revisa el número de teléfono.", "Vérifiez le numéro.", "Confira o número de telefone.", "Bitte Telefonnummer prüfen."],
    E_wpa => ["Wi-Fi passwords are at least 8 characters.", "Las contraseñas Wi-Fi tienen al menos 8 caracteres.", "Les mots de passe Wi-Fi font au moins 8 caractères.", "Senhas de Wi-Fi têm pelo menos 8 caracteres.", "WLAN-Passwörter haben mindestens 8 Zeichen."],
    E_wep => ["WEP keys are 5, 10, 13 or 26 characters.", "Las claves WEP tienen 5, 10, 13 o 26 caracteres.", "Les clés WEP font 5, 10, 13 ou 26 caractères.", "Chaves WEP têm 5, 10, 13 ou 26 caracteres.", "WEP-Schlüssel haben 5, 10, 13 oder 26 Zeichen."],
    E_long => ["That's too much for one QR code. Try a shorter text or a link.", "Es demasiado para un código QR. Prueba un texto más corto o un enlace.", "C'est trop pour un QR code. Essayez un texte plus court ou un lien.", "É demais para um QR code. Tente um texto menor ou um link.", "Zu viel für einen QR-Code. Kürzeren Text oder einen Link verwenden."],
    E_logo => ["That picture couldn't be opened. Try a PNG or JPG.", "No se pudo abrir la imagen. Prueba PNG o JPG.", "Impossible d'ouvrir l'image. Essayez PNG ou JPG.", "Não foi possível abrir a imagem. Tente PNG ou JPG.", "Bild konnte nicht geöffnet werden. PNG oder JPG versuchen."],
    E_save => ["Couldn't save the file. Try another folder.", "No se pudo guardar. Prueba otra carpeta.", "Enregistrement impossible. Essayez un autre dossier.", "Não foi possível salvar. Tente outra pasta.", "Speichern fehlgeschlagen. Anderen Ordner versuchen."],
    Template => ["Layout", "Diseño", "Mise en page", "Layout", "Layout"],
    T_sign => ["Sign", "Cartel", "Affiche", "Cartaz", "Schild"],
    T_tent => ["Table tent", "Tarjeta de mesa", "Chevalet de table", "Display de mesa", "Tischaufsteller"],
    T_cards => ["Business cards (10)", "Tarjetas (10)", "Cartes (10)", "Cartões (10)", "Visitenkarten (10)"],
    T_stickers => ["Stickers (20)", "Pegatinas (20)", "Autocollants (20)", "Adesivos (20)", "Sticker (20)"],
    Paper => ["Paper", "Papel", "Papier", "Papel", "Papier"],
    Headline => ["Headline", "Título", "Titre", "Título", "Überschrift"],
    Details => ["Details (one per line)", "Detalles (uno por línea)", "Détails (un par ligne)", "Detalhes (um por linha)", "Details (einer pro Zeile)"],
    Footer => ["Footer", "Pie", "Pied de page", "Rodapé", "Fußzeile"],
    Accent => ["Headline color", "Color del título", "Couleur du titre", "Cor do título", "Farbe der Überschrift"],
    Guides => ["Cut / fold lines", "Líneas de corte/doblez", "Traits de coupe/pliage", "Linhas de corte/dobra", "Schnitt-/Falzlinien"],
    Save_pdf => ["Save PDF (print it from there)", "Guardar PDF (imprímelo desde ahí)", "Enregistrer le PDF (à imprimer)", "Salvar PDF (imprima de lá)", "PDF speichern (dort drucken)"],
    Print_tip => ["Tip: print at 100% / \"Actual size\" so codes and cards come out the right size.", "Consejo: imprime al 100% / \"Tamaño real\".", "Astuce : imprimez à 100 % / « Taille réelle ».", "Dica: imprima em 100% / \"Tamanho real\".", "Tipp: mit 100 % / „Tatsächliche Größe“ drucken."],
    H_link => ["Scan me", "Escanéame", "Scannez-moi", "Escaneie", "Scan mich"],
    H_review => ["Loved your visit? Leave us a review!", "¿Te gustó? ¡Déjanos una reseña!", "Vous avez aimé ? Laissez-nous un avis !", "Gostou? Deixe sua avaliação!", "Gefallen? Hinterlassen Sie eine Bewertung!"],
    H_wifi => ["Free Wi-Fi! Scan to join", "¡Wi-Fi gratis! Escanea para conectarte", "Wi-Fi gratuit ! Scannez pour vous connecter", "Wi-Fi grátis! Escaneie para conectar", "Gratis-WLAN! Scannen zum Verbinden"],
    H_contact => ["Save our contact", "Guarda nuestro contacto", "Enregistrez notre contact", "Salve nosso contato", "Kontakt speichern"],
    H_email => ["Email us", "Escríbenos", "Écrivez-nous", "Mande um e-mail", "Schreiben Sie uns"],
    H_phone => ["Call us", "Llámanos", "Appelez-nous", "Ligue para nós", "Rufen Sie an"],
    H_sms => ["Text us", "Envíanos un SMS", "Envoyez-nous un SMS", "Mande um SMS", "Schreiben Sie eine SMS"],
    D_network => ["Network", "Red", "Réseau", "Rede", "Netzwerk"],
    No_codes => ["No saved codes yet. Make one and press \"Save to My codes\".", "Aún no hay códigos. Crea uno y pulsa \"Guardar en Mis códigos\".", "Aucun code enregistré. Créez-en un puis « Ajouter à Mes codes ».", "Nenhum código salvo. Crie um e toque em \"Salvar em Meus códigos\".", "Noch keine Codes. Einen erstellen und „In Meine Codes speichern“."],
    Open => ["Open", "Abrir", "Ouvrir", "Abrir", "Öffnen"],
    Delete => ["Delete", "Eliminar", "Supprimer", "Excluir", "Löschen"],
    Delete_q => ["Delete this code? This can't be undone.", "¿Eliminar este código? No se puede deshacer.", "Supprimer ce code ? Action irréversible.", "Excluir este código? Não dá para desfazer.", "Diesen Code löschen? Das ist endgültig."],
    Cancel => ["Cancel", "Cancelar", "Annuler", "Cancelar", "Abbrechen"],
    Code_name => ["Name (only you see it)", "Nombre (solo para ti)", "Nom (visible par vous seul)", "Nome (só você vê)", "Name (nur für Sie)"],
    Language => ["Language", "Idioma", "Langue", "Idioma", "Sprache"],
    Feedback => ["Send feedback", "Enviar comentarios", "Envoyer un avis", "Enviar feedback", "Feedback senden"],
    Like => ["I like it", "Me gusta", "J'aime", "Gostei", "Gefällt mir"],
    Dislike => ["Something's wrong", "Algo falla", "Quelque chose cloche", "Algo está errado", "Etwas stimmt nicht"],
    Feedback_note => ["Opens your email app. Nothing is sent without you.", "Abre tu app de correo. No se envía nada sin ti.", "Ouvre votre messagerie. Rien n'est envoyé sans vous.", "Abre seu e-mail. Nada é enviado sem você.", "Öffnet Ihr E-Mail-Programm. Nichts wird ohne Sie gesendet."],
    About => ["About", "Acerca de", "À propos", "Sobre", "Über"],
    About_text => [
        "Masukaba makes static QR codes: the information is stored in the picture itself, so your codes never expire, never stop working, and nobody can charge you to keep them on. No account, no tracking, no internet needed.",
        "Masukaba crea códigos QR estáticos: la información va dentro de la imagen, así que nunca caducan ni dejan de funcionar, y nadie puede cobrarte por mantenerlos. Sin cuenta, sin rastreo, sin internet.",
        "Masukaba crée des QR codes statiques : l'information est dans l'image, donc vos codes n'expirent jamais et personne ne peut vous faire payer pour les garder actifs. Sans compte, sans pistage, sans internet.",
        "O Masukaba cria QR codes estáticos: a informação fica na própria imagem, então seus códigos nunca expiram nem param de funcionar, e ninguém pode cobrar para mantê-los. Sem conta, sem rastreamento, sem internet.",
        "Masukaba erstellt statische QR-Codes: Die Daten stecken im Bild selbst, deshalb laufen Ihre Codes nie ab und niemand kann Geld fürs Weiterbetreiben verlangen. Kein Konto, kein Tracking, kein Internet nötig."],
    Open_source => ["Free and open source (Apache License 2.0)", "Libre y de código abierto (Licencia Apache 2.0)", "Libre et open source (licence Apache 2.0)", "Livre e de código aberto (Licença Apache 2.0)", "Frei und Open Source (Apache-Lizenz 2.0)"],
    Promise => ["Static codes · never expire · no account · no tracking · works offline", "Códigos estáticos · nunca caducan · sin cuenta · sin rastreo · sin internet", "Codes statiques · n'expirent jamais · sans compte · sans pistage · hors ligne", "Códigos estáticos · nunca expiram · sem conta · sem rastreio · offline", "Statische Codes · laufen nie ab · kein Konto · kein Tracking · offline"],
    Licenses => ["Open-source licenses", "Licencias de código abierto", "Licences open source", "Licenças de código aberto", "Open-Source-Lizenzen"],
    Kind_event => ["Event", "Evento", "Événement", "Evento", "Termin"],
    Kind_location => ["Map location", "Ubicación", "Lieu", "Localização", "Ort"],
    Kind_payment => ["Payment link", "Enlace de pago", "Lien de paiement", "Link de pagamento", "Zahlungslink"],
    F_event_title => ["Event name", "Nombre del evento", "Nom de l'événement", "Nome do evento", "Name des Termins"],
    F_start_date => ["Start date (YYYY-MM-DD)", "Fecha de inicio (AAAA-MM-DD)", "Date de début (AAAA-MM-JJ)", "Data de início (AAAA-MM-DD)", "Startdatum (JJJJ-MM-TT)"],
    F_start_time => ["Start time (empty = all day)", "Hora de inicio (vacío = todo el día)", "Heure de début (vide = toute la journée)", "Hora de início (vazio = dia todo)", "Startzeit (leer = ganztägig)"],
    F_end_date => ["End date (optional)", "Fecha de fin (opcional)", "Date de fin (facultatif)", "Data de término (opcional)", "Enddatum (optional)"],
    F_end_time => ["End time (optional)", "Hora de fin (opcional)", "Heure de fin (facultatif)", "Hora de término (opcional)", "Endzeit (optional)"],
    F_place => ["Place", "Lugar", "Lieu", "Local", "Ort"],
    F_lat => ["Latitude", "Latitud", "Latitude", "Latitude", "Breitengrad"],
    F_lng => ["Longitude", "Longitud", "Longitude", "Longitude", "Längengrad"],
    F_or_coords => ["…or use latitude and longitude instead", "…o usa latitud y longitud", "…ou utilisez la latitude et la longitude", "…ou use latitude e longitude", "…oder Breiten- und Längengrad verwenden"],
    F_pay_app => ["App", "App", "Application", "App", "App"],
    F_handle => ["Your username or $cashtag", "Tu usuario o $cashtag", "Votre identifiant ou $cashtag", "Seu usuário ou $cashtag", "Ihr Benutzername oder $Cashtag"],
    F_amount => ["Amount (optional)", "Importe (opcional)", "Montant (facultatif)", "Valor (opcional)", "Betrag (optional)"],
    Pay_note => ["Opens your public payment page. Masukaba never touches money. Not affiliated with PayPal, Venmo or Cash App.", "Abre tu página pública de pago. Masukaba nunca maneja dinero. Sin relación con PayPal, Venmo ni Cash App.", "Ouvre votre page de paiement publique. Masukaba ne touche jamais à l'argent. Non affilié à PayPal, Venmo ou Cash App.", "Abre sua página pública de pagamento. O Masukaba nunca mexe com dinheiro. Sem vínculo com PayPal, Venmo ou Cash App.", "Öffnet Ihre öffentliche Zahlungsseite. Masukaba berührt nie Geld. Keine Verbindung zu PayPal, Venmo oder Cash App."],
    E_date => ["Please write the date like 2026-12-20.", "Escribe la fecha así: 2026-12-20.", "Écrivez la date ainsi : 2026-12-20.", "Escreva a data assim: 2026-12-20.", "Datum bitte so schreiben: 2026-12-20."],
    E_time => ["Please write the time like 19:30 or 7:30 pm.", "Escribe la hora así: 19:30.", "Écrivez l'heure ainsi : 19:30.", "Escreva a hora assim: 19:30.", "Uhrzeit bitte so schreiben: 19:30."],
    E_end => ["The end is before the start.", "El fin es anterior al inicio.", "La fin est avant le début.", "O término é antes do início.", "Das Ende liegt vor dem Beginn."],
    E_location => ["Latitude is -90 to 90 and longitude -180 to 180.", "La latitud va de -90 a 90 y la longitud de -180 a 180.", "La latitude va de -90 à 90 et la longitude de -180 à 180.", "Latitude vai de -90 a 90 e longitude de -180 a 180.", "Breitengrad -90 bis 90, Längengrad -180 bis 180."],
    E_handle => ["Usernames use only letters, numbers, - and _.", "Los usuarios solo usan letras, números, - y _.", "Les identifiants n'utilisent que lettres, chiffres, - et _.", "Usuários usam só letras, números, - e _.", "Benutzernamen nur mit Buchstaben, Ziffern, - und _."],
    E_amount => ["Please write the amount like 12.50.", "Escribe el importe así: 12.50.", "Écrivez le montant ainsi : 12.50.", "Escreva o valor assim: 12.50.", "Betrag bitte so schreiben: 12.50."],
    H_event => ["Add it to your calendar", "Agrégalo a tu calendario", "Ajoutez-le à votre agenda", "Adicione à sua agenda", "In den Kalender eintragen"],
    H_location => ["Find us on the map", "Encuéntranos en el mapa", "Trouvez-nous sur la carte", "Encontre-nos no mapa", "Finden Sie uns auf der Karte"],
    H_payment => ["Scan to pay", "Escanea para pagar", "Scannez pour payer", "Escaneie para pagar", "Scannen zum Bezahlen"],
    H_menu => ["Scan for our menu", "Escanea para ver el menú", "Scannez pour voir le menu", "Escaneie para ver o cardápio", "Scannen für die Speisekarte"],
    H_follow => ["Follow us", "Síguenos", "Suivez-nous", "Siga-nos", "Folgen Sie uns"],
    Tab_scan => ["Scan", "Escanear", "Scanner", "Escanear", "Scannen"],
    Tab_batch => ["Batch", "Lote", "Lot", "Lote", "Stapel"],
    Scan_intro => ["Check any QR code before you trust it: open a picture or screenshot of it, paste one, or drop it on this window. Nothing leaves your computer.", "Revisa cualquier código QR antes de confiar en él: abre una foto o captura, pégala o suéltala en esta ventana. Nada sale de tu equipo.", "Vérifiez un QR code avant de lui faire confiance : ouvrez une photo ou une capture, collez-la ou déposez-la ici. Rien ne quitte votre ordinateur.", "Confira qualquer QR code antes de confiar nele: abra uma foto ou print, cole ou solte nesta janela. Nada sai do seu computador.", "Prüfen Sie jeden QR-Code, bevor Sie ihm trauen: Foto oder Screenshot öffnen, einfügen oder hierher ziehen. Nichts verlässt Ihren Computer."],
    Open_picture => ["Open picture…", "Abrir imagen…", "Ouvrir une image…", "Abrir imagem…", "Bild öffnen…"],
    Paste_image => ["Paste picture", "Pegar imagen", "Coller l'image", "Colar imagem", "Bild einfügen"],
    Scan_none => ["No QR code found in that picture. Try a sharper, closer picture.", "No se encontró ningún código QR. Prueba una imagen más nítida y cercana.", "Aucun QR code trouvé. Essayez une image plus nette et plus proche.", "Nenhum QR code encontrado. Tente uma imagem mais nítida e próxima.", "Kein QR-Code gefunden. Schärferes, näheres Bild versuchen."],
    Scan_found => ["Inside this code", "Dentro de este código", "Contenu du code", "Dentro deste código", "Inhalt des Codes"],
    Make_copy => ["Make a never-expiring copy", "Crear una copia que nunca caduca", "Créer une copie qui n'expire jamais", "Criar uma cópia que nunca expira", "Dauerhafte Kopie erstellen"],
    Copy_text => ["Copy text", "Copiar texto", "Copier le texte", "Copiar texto", "Text kopieren"],
    R_none => ["No warning signs found. Still, only open links you trust.", "Sin señales de alerta. Aun así, abre solo enlaces de confianza.", "Aucun signal d'alerte. N'ouvrez quand même que des liens de confiance.", "Nenhum sinal de alerta. Mesmo assim, abra só links confiáveis.", "Keine Warnzeichen gefunden. Trotzdem nur vertrauenswürdige Links öffnen."],
    R_https => ["Not secure (http, not https).", "No es seguro (http, no https).", "Non sécurisé (http, pas https).", "Não seguro (http, não https).", "Nicht sicher (http statt https)."],
    R_ip => ["Goes to a bare number address instead of a website name.", "Va a una dirección numérica en vez de un nombre de sitio.", "Mène à une adresse numérique au lieu d'un nom de site.", "Vai para um endereço numérico em vez de um nome de site.", "Führt zu einer Zahlenadresse statt zu einem Webseitennamen."],
    R_lookalike => ["Uses look-alike letters that can imitate a real site.", "Usa letras parecidas que pueden imitar un sitio real.", "Utilise des lettres trompeuses qui imitent un vrai site.", "Usa letras parecidas que podem imitar um site real.", "Verwendet ähnlich aussehende Zeichen, die echte Seiten nachahmen."],
    R_short => ["A short link: you can't see where it really goes.", "Enlace corto: no se ve adónde lleva de verdad.", "Lien raccourci : on ne voit pas où il mène vraiment.", "Link encurtado: não dá para ver aonde leva.", "Kurzlink: Das echte Ziel ist nicht sichtbar."],
    R_dynamic => ["Made with a \"dynamic\" QR service: it can stop working if their plan ends.", "Hecho con un servicio QR \"dinámico\": puede dejar de funcionar si termina su plan.", "Créé avec un service QR « dynamique » : il peut cesser de fonctionner à la fin de l'abonnement.", "Feito com um serviço de QR \"dinâmico\": pode parar de funcionar se o plano acabar.", "Mit einem „dynamischen“ QR-Dienst erstellt: Kann nach Abo-Ende aufhören zu funktionieren."],
    R_dynamic_tip => ["To replace it: open the link once in your browser, copy the address it lands on, and make a static code with that.", "Para reemplazarlo: abre el enlace una vez, copia la dirección final y crea un código estático con ella.", "Pour le remplacer : ouvrez le lien une fois, copiez l'adresse finale et créez un code statique avec.", "Para substituir: abra o link uma vez, copie o endereço final e crie um código estático com ele.", "Ersetzen: Link einmal öffnen, die Zieladresse kopieren und damit einen statischen Code erstellen."],
    R_user => ["Has a hidden \"@\" trick: the real site is the part after the @.", "Tiene un truco con \"@\": el sitio real es lo que va después de la @.", "Contient une astuce « @ » : le vrai site est après le @.", "Tem um truque com \"@\": o site real é o que vem depois do @.", "Enthält einen „@“-Trick: Die echte Seite steht nach dem @."],
    R_brand => ["Mentions \"{brand}\" but isn't {brand}'s real website.", "Menciona \"{brand}\" pero no es el sitio real de {brand}.", "Mentionne « {brand} » mais n'est pas le vrai site de {brand}.", "Menciona \"{brand}\" mas não é o site real de {brand}.", "Nennt „{brand}“, ist aber nicht die echte Seite von {brand}."],
    R_file => ["Downloads a program or archive instead of opening a page.", "Descarga un programa o archivo en vez de abrir una página.", "Télécharge un programme ou une archive au lieu d'ouvrir une page.", "Baixa um programa ou arquivo em vez de abrir uma página.", "Lädt ein Programm oder Archiv herunter, statt eine Seite zu öffnen."],
    R_scheme => ["Not a normal web link. Don't open it.", "No es un enlace web normal. No lo abras.", "Ce n'est pas un lien web normal. Ne l'ouvrez pas.", "Não é um link web normal. Não abra.", "Kein normaler Weblink. Nicht öffnen."],
    Heads_up => ["Heads up", "Atención", "Attention", "Atenção", "Hinweis"],
    Batch_intro => ["Make many codes at once. Paste a list or cells from Excel or Google Sheets, or open a CSV file. One code per row. Optional columns: name, url, text, phone, email, ssid, password.", "Crea muchos códigos a la vez. Pega una lista o celdas de Excel o Google Sheets, o abre un CSV. Un código por fila. Columnas opcionales: name, url, text, phone, email, ssid, password.", "Créez beaucoup de codes d'un coup. Collez une liste ou des cellules d'Excel ou Google Sheets, ou ouvrez un CSV. Un code par ligne. Colonnes facultatives : name, url, text, phone, email, ssid, password.", "Crie muitos códigos de uma vez. Cole uma lista ou células do Excel ou Google Sheets, ou abra um CSV. Um código por linha. Colunas opcionais: name, url, text, phone, email, ssid, password.", "Viele Codes auf einmal. Liste oder Zellen aus Excel/Google Sheets einfügen oder CSV öffnen. Ein Code pro Zeile. Optionale Spalten: name, url, text, phone, email, ssid, password."],
    Open_csv => ["Open CSV…", "Abrir CSV…", "Ouvrir un CSV…", "Abrir CSV…", "CSV öffnen…"],
    Batch_ready => ["Codes ready: {n}", "Códigos listos: {n}", "Codes prêts : {n}", "Códigos prontos: {n}", "Fertige Codes: {n}"],
    Batch_bad => ["Rows that need a fix (skipped): {n}", "Filas por corregir (se omiten): {n}", "Lignes à corriger (ignorées) : {n}", "Linhas para corrigir (puladas): {n}", "Zu korrigierende Zeilen (übersprungen): {n}"],
    Line => ["Line", "Línea", "Ligne", "Linha", "Zeile"],
    Batch_style => ["Codes use the style and logo from the Make tab.", "Los códigos usan el estilo y logo de la pestaña Crear.", "Les codes reprennent le style et le logo de l'onglet Créer.", "Os códigos usam o estilo e o logo da aba Criar.", "Codes nutzen Stil und Logo aus „Erstellen“."],
    Save_zip => ["Save all (ZIP of PNG + SVG)", "Guardar todo (ZIP con PNG + SVG)", "Tout enregistrer (ZIP PNG + SVG)", "Salvar tudo (ZIP de PNG + SVG)", "Alle speichern (ZIP mit PNG + SVG)"],
    Batch_pdf => ["Print sheets (PDF)", "Hojas para imprimir (PDF)", "Planches à imprimer (PDF)", "Folhas para imprimir (PDF)", "Druckbögen (PDF)"],
    Batch_label => ["Print each row's name with its code", "Imprimir el nombre de cada fila con su código", "Imprimer le nom de chaque ligne avec son code", "Imprimir o nome de cada linha com o código", "Namen jeder Zeile mitdrucken"],
    Working => ["Working…", "Procesando…", "En cours…", "Processando…", "Wird erstellt…"],
    Brand_kit => ["Brand kit", "Kit de marca", "Kit de marque", "Kit da marca", "Marken-Kit"],
    Kit_save => ["Save as kit", "Guardar como kit", "Enregistrer le kit", "Salvar como kit", "Als Kit speichern"],
    Kit_name => ["Kit name", "Nombre del kit", "Nom du kit", "Nome do kit", "Name des Kits"],
    Kit_hint => ["Save your colors and logo once, then use them in one click.", "Guarda tus colores y logo una vez y úsalos con un clic.", "Enregistrez vos couleurs et logo une fois, puis réutilisez-les en un clic.", "Salve suas cores e logo uma vez e use com um clique.", "Farben und Logo einmal speichern, dann mit einem Klick nutzen."],
    T_flyer => ["Flyers (2)", "Volantes (2)", "Flyers (2)", "Panfletos (2)", "Flyer (2)"],
    T_minisign => ["Mini signs (4): menus, doors, counters", "Mini carteles (4): menús, puertas, mostradores", "Mini-affiches (4) : menus, portes, comptoirs", "Mini cartazes (4): cardápios, portas, balcões", "Mini-Schilder (4): Karten, Türen, Theken"],
    Wording => ["Quick wording", "Texto rápido", "Texte rapide", "Texto rápido", "Schnelltext"],
    W_menu => ["Menu", "Menú", "Menu", "Cardápio", "Speisekarte"],
    W_follow => ["Follow us", "Síguenos", "Suivez-nous", "Siga-nos", "Folgen"],
    Save_eps => ["Save EPS", "Guardar EPS", "Enregistrer EPS", "Salvar EPS", "EPS speichern"],
    Theme => ["Look", "Apariencia", "Apparence", "Aparência", "Aussehen"],
    Theme_system => ["Same as Windows", "Igual que el sistema", "Comme le système", "Igual ao sistema", "Wie das System"],
    Theme_light => ["Light", "Claro", "Clair", "Claro", "Hell"],
    Theme_dark => ["Dark", "Oscuro", "Sombre", "Escuro", "Dunkel"],
    Shortcuts => ["Keyboard shortcuts", "Atajos de teclado", "Raccourcis clavier", "Atalhos de teclado", "Tastenkürzel"],
    Shortcuts_text => ["Ctrl+1…5  switch tabs\nCtrl+S  save PNG\nCtrl+Shift+C  copy image\nCtrl+D  save to My codes\nCtrl+P  print\nCtrl+O  open (logo, CSV or picture to scan)\nF1  this list", "Ctrl+1…5  cambiar de pestaña\nCtrl+S  guardar PNG\nCtrl+Mayús+C  copiar imagen\nCtrl+D  guardar en Mis códigos\nCtrl+P  imprimir\nCtrl+O  abrir (logo, CSV o imagen a escanear)\nF1  esta lista", "Ctrl+1…5  changer d'onglet\nCtrl+S  enregistrer le PNG\nCtrl+Maj+C  copier l'image\nCtrl+D  ajouter à Mes codes\nCtrl+P  imprimer\nCtrl+O  ouvrir (logo, CSV ou image à scanner)\nF1  cette liste", "Ctrl+1…5  trocar de aba\nCtrl+S  salvar PNG\nCtrl+Shift+C  copiar imagem\nCtrl+D  salvar em Meus códigos\nCtrl+P  imprimir\nCtrl+O  abrir (logo, CSV ou imagem para escanear)\nF1  esta lista", "Strg+1…5  Tab wechseln\nStrg+S  PNG speichern\nStrg+Umschalt+C  Bild kopieren\nStrg+D  in Meine Codes speichern\nStrg+P  drucken\nStrg+O  öffnen (Logo, CSV oder Bild zum Scannen)\nF1  diese Liste"],
    Drop_here => ["Drop it here: a picture becomes your logo, a CSV becomes a batch, a QR picture is scanned.", "Suéltalo aquí: una imagen será tu logo, un CSV un lote, y una foto de un QR se escanea.", "Déposez ici : une image devient votre logo, un CSV un lot, une photo de QR est scannée.", "Solte aqui: uma imagem vira seu logo, um CSV vira um lote, uma foto de QR é escaneada.", "Hier ablegen: Bild wird Logo, CSV wird Stapel, QR-Foto wird gescannt."],
    E_drop => ["Masukaba can't use that file. Try a PNG, JPG or CSV.", "Masukaba no puede usar ese archivo. Prueba PNG, JPG o CSV.", "Masukaba ne peut pas utiliser ce fichier. Essayez PNG, JPG ou CSV.", "O Masukaba não pode usar esse arquivo. Tente PNG, JPG ou CSV.", "Masukaba kann diese Datei nicht verwenden. PNG, JPG oder CSV versuchen."],
    Logo_added => ["Logo added", "Logo añadido", "Logo ajouté", "Logo adicionado", "Logo hinzugefügt"],
    Oops => ["Masukaba hit a problem and needs to close. Nothing you saved was lost. Details are in the log file:", "Masukaba tuvo un problema y debe cerrarse. No se perdió nada guardado. Detalles en el registro:", "Masukaba a rencontré un problème et doit se fermer. Rien de ce que vous avez enregistré n'est perdu. Détails dans le journal :", "O Masukaba teve um problema e precisa fechar. Nada salvo foi perdido. Detalhes no log:", "Masukaba hatte ein Problem und muss schließen. Gespeichertes ist nicht verloren. Details in der Protokolldatei:"],
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_empty_strings() {
        // Spot-check a few keys in every language (the macro guarantees all are present).
        for l in Lang::ALL {
            for s in [
                S::Getting_ready,
                S::Scans_ok,
                S::About_text,
                S::Oops,
                S::H_wifi,
            ] {
                assert!(!t(l, s).trim().is_empty());
            }
        }
    }
    #[test]
    fn detect_from_code() {
        assert_eq!(Lang::from_code("es_MX.UTF-8"), Some(Lang::Es));
        assert_eq!(Lang::from_code("pt_BR"), Some(Lang::Pt));
        assert_eq!(Lang::from_code("xx"), None);
    }
}
