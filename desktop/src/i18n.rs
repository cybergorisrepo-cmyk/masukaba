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
#[cfg(not(windows))]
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
