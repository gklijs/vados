use crate::page_date::PageDate;

/// The text vados itself puts on every page -- as opposed to the text the
/// maintainer authors -- in the site's language. See `vados.allium`'s
/// `InterfaceTextFollowsSiteLanguage`.
pub(crate) struct UiText {
    pub(crate) skip_link: &'static str,
    pub(crate) main_navigation: &'static str,
    pub(crate) breadcrumbs: &'static str,
    pub(crate) toggle_main_menu: &'static str,
    pub(crate) toggle_section_menu: &'static str,
    /// Names a dropdown's button, followed by the parent's title.
    pub(crate) subpages_of: &'static str,
    /// Ends a capped dropdown, followed by the parent's title.
    pub(crate) menu_more: &'static str,
    pub(crate) search_title: &'static str,
    pub(crate) search_intro: &'static str,
    pub(crate) search_label: &'static str,
    pub(crate) search_button: &'static str,
    pub(crate) search_needs_script: &'static str,
    pub(crate) search_searching: &'static str,
    pub(crate) search_none: &'static str,
    pub(crate) search_one: &'static str,
    /// `{n}` is replaced by the number of results.
    pub(crate) search_many: &'static str,
    pub(crate) search_failed: &'static str,
    pub(crate) event_when: &'static str,
    pub(crate) event_attendance: &'static str,
    pub(crate) event_venue: &'static str,
    pub(crate) event_address: &'static str,
    pub(crate) event_organiser: &'static str,
    pub(crate) event_cost: &'static str,
    /// Labels the people who perform or speak at an event.
    pub(crate) event_performers: &'static str,
    /// The title of the page listing every topic, and the label before a
    /// page's own topics.
    pub(crate) tags_title: &'static str,
    /// How many pages a topic has: `{n}` is the number.
    pub(crate) tag_page_count_one: &'static str,
    pub(crate) tag_page_count_many: &'static str,
    pub(crate) event_not_confirmed: &'static str,
    pub(crate) event_online: &'static str,
    pub(crate) event_in_person: &'static str,
    pub(crate) event_mixed: &'static str,
    pub(crate) event_cancelled: &'static str,
    pub(crate) event_postponed: &'static str,
    pub(crate) event_rescheduled: &'static str,
    pub(crate) event_register: &'static str,
    pub(crate) event_join_online: &'static str,
    pub(crate) event_add_to_calendar: &'static str,
    pub(crate) agenda_show_past: &'static str,
    pub(crate) agenda_hide_past: &'static str,
    pub(crate) agenda_none_upcoming: &'static str,
    pub(crate) agenda_subscribe: &'static str,
    /// What a Luma register button says when page.json gives no label.
    pub(crate) luma_register: &'static str,
    /// The contact form: the title and text of the page vados makes for it,
    /// its field labels and button, and its thank-you and error pages.
    pub(crate) contact_title: &'static str,
    pub(crate) contact_intro: &'static str,
    pub(crate) contact_name: &'static str,
    pub(crate) contact_first_name: &'static str,
    pub(crate) contact_last_name: &'static str,
    pub(crate) contact_email: &'static str,
    pub(crate) contact_phone: &'static str,
    pub(crate) contact_subject: &'static str,
    pub(crate) contact_message: &'static str,
    pub(crate) contact_optional: &'static str,
    pub(crate) contact_submit: &'static str,
    pub(crate) contact_honeypot: &'static str,
    pub(crate) contact_needs_script: &'static str,
    pub(crate) contact_thanks_title: &'static str,
    pub(crate) contact_thanks_text: &'static str,
    pub(crate) contact_error_title: &'static str,
    pub(crate) contact_error_text: &'static str,
    pub(crate) contact_markdown_note: &'static str,
    /// The link to a section's Atom feed, on the section's own page.
    pub(crate) subscribe_feed: &'static str,
    /// How long a page takes to read, after its date: `{n}` is the minutes.
    pub(crate) reading_time: &'static str,
    /// Month names, January first, as they appear inside a written date.
    months: [&'static str; 12],
    /// Writes a date from its day, month name and year.
    date_pattern: fn(u8, &str, u16) -> String,
}

impl UiText {
    /// A page's date as a reader of the site's language would write it. The
    /// time of day, when there is one, only breaks ties in ordering and is
    /// not shown. See `vados.allium`'s `DatesAreReadable`.
    pub(crate) fn format_date(&self, date: &PageDate) -> String {
        let month = self.months[usize::from(date.month() - 1)];
        (self.date_pattern)(date.day(), month, date.year())
    }
}

const EN: UiText = UiText {
    skip_link: "Skip to main content",
    main_navigation: "Main navigation",
    breadcrumbs: "Breadcrumbs",
    toggle_main_menu: "Toggle main menu",
    toggle_section_menu: "Toggle section menu",
    subpages_of: "Subpages of",
    menu_more: "More in",
    search_title: "Search",
    search_intro: "Search all pages of this site.",
    search_label: "Search terms",
    search_button: "Search",
    search_needs_script:
        "Searching this site needs JavaScript, which is turned off or blocked in your browser.",
    search_searching: "Searching…",
    search_none: "Nothing found.",
    search_one: "1 result",
    search_many: "{n} results",
    search_failed: "The search could not be loaded. Please try again.",
    event_when: "When",
    event_attendance: "Attendance",
    event_venue: "Where",
    event_address: "Address",
    event_organiser: "Organiser",
    event_cost: "Cost",
    event_performers: "With",
    tags_title: "Topics",
    tag_page_count_one: "1 page",
    tag_page_count_many: "{n} pages",
    event_not_confirmed: "Not confirmed",
    event_online: "Online",
    event_in_person: "In person",
    event_mixed: "In person and online",
    event_cancelled: "Cancelled",
    event_postponed: "Postponed",
    event_rescheduled: "Rescheduled",
    event_register: "Register",
    event_join_online: "Join online",
    event_add_to_calendar: "Add to calendar",
    agenda_show_past: "Show past events",
    agenda_hide_past: "Hide past events",
    agenda_none_upcoming: "No upcoming events.",
    agenda_subscribe: "Subscribe to this calendar",
    luma_register: "Register",
    contact_title: "Contact",
    contact_intro: "Send us a message.",
    contact_name: "Name",
    contact_first_name: "First name",
    contact_last_name: "Last name",
    contact_email: "Email address",
    contact_phone: "Phone",
    contact_subject: "Subject",
    contact_message: "Message",
    contact_optional: "(optional)",
    contact_submit: "Send",
    contact_honeypot: "Leave this field empty",
    contact_needs_script: "Sending this form needs JavaScript for its spam check, which is turned off or blocked in your browser.",
    contact_thanks_title: "Thank you",
    contact_thanks_text: "Your message has been sent. We will get back to you as soon as we can.",
    contact_error_title: "Not sent",
    contact_error_text: "Your message could not be sent. Please go back and try again.",
    contact_markdown_note: "The contact form is on the HTML version of this page.",
    subscribe_feed: "Subscribe (Atom feed)",
    reading_time: "{n} min read",
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    date_pattern: |d, m, y| format!("{d} {m} {y}"),
};

const NL: UiText = UiText {
    skip_link: "Naar de hoofdinhoud",
    main_navigation: "Hoofdnavigatie",
    breadcrumbs: "Kruimelpad",
    toggle_main_menu: "Hoofdmenu openen of sluiten",
    toggle_section_menu: "Sectiemenu openen of sluiten",
    subpages_of: "Subpagina's van",
    menu_more: "Meer in",
    search_title: "Zoeken",
    search_intro: "Doorzoek alle pagina's van deze site.",
    search_label: "Zoektermen",
    search_button: "Zoeken",
    search_needs_script:
        "Zoeken op deze site werkt met JavaScript, dat in je browser uit staat of geblokkeerd is.",
    search_searching: "Bezig met zoeken…",
    search_none: "Niets gevonden.",
    search_one: "1 resultaat",
    search_many: "{n} resultaten",
    search_failed: "De zoekfunctie kon niet worden geladen. Probeer het opnieuw.",
    event_when: "Wanneer",
    event_attendance: "Deelname",
    event_venue: "Waar",
    event_address: "Adres",
    event_organiser: "Organisator",
    event_cost: "Kosten",
    event_performers: "Met",
    tags_title: "Onderwerpen",
    tag_page_count_one: "1 pagina",
    tag_page_count_many: "{n} pagina's",
    event_not_confirmed: "Niet bevestigd",
    event_online: "Online",
    event_in_person: "Op locatie",
    event_mixed: "Op locatie en online",
    event_cancelled: "Afgelast",
    event_postponed: "Uitgesteld",
    event_rescheduled: "Verplaatst",
    event_register: "Aanmelden",
    event_join_online: "Online deelnemen",
    event_add_to_calendar: "Toevoegen aan agenda",
    agenda_show_past: "Eerdere activiteiten tonen",
    agenda_hide_past: "Eerdere activiteiten verbergen",
    agenda_none_upcoming: "Geen komende activiteiten.",
    agenda_subscribe: "Abonneren op deze agenda",
    luma_register: "Aanmelden",
    contact_title: "Contact",
    contact_intro: "Stuur ons een bericht.",
    contact_name: "Naam",
    contact_first_name: "Voornaam",
    contact_last_name: "Achternaam",
    contact_email: "E-mailadres",
    contact_phone: "Telefoon",
    contact_subject: "Onderwerp",
    contact_message: "Vraag of opmerking",
    contact_optional: "(niet verplicht)",
    contact_submit: "Versturen",
    contact_honeypot: "Laat dit veld leeg",
    contact_needs_script: "Dit formulier werkt met JavaScript om spam tegen te houden, en dat staat in je browser uit of is geblokkeerd.",
    contact_thanks_title: "Bedankt",
    contact_thanks_text: "Je bericht is verstuurd. We reageren zo snel mogelijk.",
    contact_error_title: "Niet verstuurd",
    contact_error_text: "Je bericht kon niet worden verstuurd. Ga terug en probeer het opnieuw.",
    contact_markdown_note: "Het contactformulier staat op de HTML-versie van deze pagina.",
    subscribe_feed: "Abonneren (Atom-feed)",
    reading_time: "{n} min. leestijd",
    months: [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ],
    date_pattern: |d, m, y| format!("{d} {m} {y}"),
};

const DE: UiText = UiText {
    skip_link: "Zum Hauptinhalt springen",
    main_navigation: "Hauptnavigation",
    breadcrumbs: "Brotkrümelnavigation",
    toggle_main_menu: "Hauptmenü ein- oder ausblenden",
    toggle_section_menu: "Bereichsmenü ein- oder ausblenden",
    subpages_of: "Unterseiten von",
    menu_more: "Mehr in",
    search_title: "Suche",
    search_intro: "Alle Seiten dieser Website durchsuchen.",
    search_label: "Suchbegriffe",
    search_button: "Suchen",
    search_needs_script: "Die Suche auf dieser Website benötigt JavaScript, das in Ihrem Browser deaktiviert oder blockiert ist.",
    search_searching: "Suche läuft…",
    search_none: "Nichts gefunden.",
    search_one: "1 Ergebnis",
    search_many: "{n} Ergebnisse",
    search_failed: "Die Suche konnte nicht geladen werden. Bitte versuchen Sie es erneut.",
    event_when: "Wann",
    event_attendance: "Teilnahme",
    event_venue: "Wo",
    event_address: "Adresse",
    event_organiser: "Veranstalter",
    event_cost: "Kosten",
    event_performers: "Mit",
    tags_title: "Themen",
    tag_page_count_one: "1 Seite",
    tag_page_count_many: "{n} Seiten",
    event_not_confirmed: "Nicht bestätigt",
    event_online: "Online",
    event_in_person: "Vor Ort",
    event_mixed: "Vor Ort und online",
    event_cancelled: "Abgesagt",
    event_postponed: "Verschoben",
    event_rescheduled: "Neu angesetzt",
    event_register: "Anmelden",
    event_join_online: "Online teilnehmen",
    event_add_to_calendar: "Zum Kalender hinzufügen",
    agenda_show_past: "Vergangene Termine anzeigen",
    agenda_hide_past: "Vergangene Termine ausblenden",
    agenda_none_upcoming: "Keine anstehenden Termine.",
    agenda_subscribe: "Diesen Kalender abonnieren",
    luma_register: "Anmelden",
    contact_title: "Kontakt",
    contact_intro: "Schreiben Sie uns eine Nachricht.",
    contact_name: "Name",
    contact_first_name: "Vorname",
    contact_last_name: "Nachname",
    contact_email: "E-Mail-Adresse",
    contact_phone: "Telefon",
    contact_subject: "Betreff",
    contact_message: "Nachricht",
    contact_optional: "(optional)",
    contact_submit: "Senden",
    contact_honeypot: "Dieses Feld leer lassen",
    contact_needs_script: "Dieses Formular benötigt für seinen Spamschutz JavaScript, das in Ihrem Browser deaktiviert oder blockiert ist.",
    contact_thanks_title: "Vielen Dank",
    contact_thanks_text: "Ihre Nachricht wurde gesendet. Wir melden uns so bald wie möglich.",
    contact_error_title: "Nicht gesendet",
    contact_error_text: "Ihre Nachricht konnte nicht gesendet werden. Bitte gehen Sie zurück und versuchen Sie es erneut.",
    contact_markdown_note: "Das Kontaktformular steht in der HTML-Version dieser Seite.",
    subscribe_feed: "Abonnieren (Atom-Feed)",
    reading_time: "{n} Min. Lesezeit",
    months: [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    date_pattern: |d, m, y| format!("{d}. {m} {y}"),
};

const FR: UiText = UiText {
    skip_link: "Aller au contenu principal",
    main_navigation: "Navigation principale",
    breadcrumbs: "Fil d'Ariane",
    toggle_main_menu: "Afficher ou masquer le menu principal",
    toggle_section_menu: "Afficher ou masquer le menu de la section",
    subpages_of: "Sous-pages de",
    menu_more: "Plus dans",
    search_title: "Recherche",
    search_intro: "Rechercher dans toutes les pages de ce site.",
    search_label: "Termes de recherche",
    search_button: "Rechercher",
    search_needs_script:
        "La recherche sur ce site nécessite JavaScript, désactivé ou bloqué dans votre navigateur.",
    search_searching: "Recherche en cours…",
    search_none: "Aucun résultat.",
    search_one: "1 résultat",
    search_many: "{n} résultats",
    search_failed: "La recherche n'a pas pu être chargée. Veuillez réessayer.",
    event_when: "Quand",
    event_attendance: "Participation",
    event_venue: "Où",
    event_address: "Adresse",
    event_organiser: "Organisateur",
    event_cost: "Coût",
    event_performers: "Avec",
    tags_title: "Sujets",
    tag_page_count_one: "1 page",
    tag_page_count_many: "{n} pages",
    event_not_confirmed: "Non confirmé",
    event_online: "En ligne",
    event_in_person: "Sur place",
    event_mixed: "Sur place et en ligne",
    event_cancelled: "Annulé",
    event_postponed: "Reporté",
    event_rescheduled: "Reprogrammé",
    event_register: "S'inscrire",
    event_join_online: "Participer en ligne",
    event_add_to_calendar: "Ajouter au calendrier",
    agenda_show_past: "Afficher les événements passés",
    agenda_hide_past: "Masquer les événements passés",
    agenda_none_upcoming: "Aucun événement à venir.",
    agenda_subscribe: "S'abonner à ce calendrier",
    luma_register: "S'inscrire",
    contact_title: "Contact",
    contact_intro: "Envoyez-nous un message.",
    contact_name: "Nom",
    contact_first_name: "Prénom",
    contact_last_name: "Nom de famille",
    contact_email: "Adresse e-mail",
    contact_phone: "Téléphone",
    contact_subject: "Objet",
    contact_message: "Message",
    contact_optional: "(facultatif)",
    contact_submit: "Envoyer",
    contact_honeypot: "Laissez ce champ vide",
    contact_needs_script: "L'envoi de ce formulaire nécessite JavaScript pour sa protection contre le spam, désactivé ou bloqué dans votre navigateur.",
    contact_thanks_title: "Merci",
    contact_thanks_text: "Votre message a été envoyé. Nous vous répondrons dès que possible.",
    contact_error_title: "Message non envoyé",
    contact_error_text: "Votre message n'a pas pu être envoyé. Veuillez revenir en arrière et réessayer.",
    contact_markdown_note: "Le formulaire de contact se trouve sur la version HTML de cette page.",
    subscribe_feed: "S'abonner (flux Atom)",
    reading_time: "{n} min de lecture",
    months: [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    date_pattern: |d, m, y| match d {
        1 => format!("1er {m} {y}"),
        _ => format!("{d} {m} {y}"),
    },
};

const ES: UiText = UiText {
    skip_link: "Saltar al contenido principal",
    main_navigation: "Navegación principal",
    breadcrumbs: "Ruta de navegación",
    toggle_main_menu: "Mostrar u ocultar el menú principal",
    toggle_section_menu: "Mostrar u ocultar el menú de la sección",
    subpages_of: "Subpáginas de",
    menu_more: "Más en",
    search_title: "Buscar",
    search_intro: "Buscar en todas las páginas de este sitio.",
    search_label: "Términos de búsqueda",
    search_button: "Buscar",
    search_needs_script:
        "La búsqueda en este sitio necesita JavaScript, desactivado o bloqueado en tu navegador.",
    search_searching: "Buscando…",
    search_none: "No se ha encontrado nada.",
    search_one: "1 resultado",
    search_many: "{n} resultados",
    search_failed: "No se ha podido cargar la búsqueda. Inténtalo de nuevo.",
    event_when: "Cuándo",
    event_attendance: "Asistencia",
    event_venue: "Dónde",
    event_address: "Dirección",
    event_organiser: "Organización",
    event_cost: "Coste",
    event_performers: "Con",
    tags_title: "Temas",
    tag_page_count_one: "1 página",
    tag_page_count_many: "{n} páginas",
    event_not_confirmed: "Sin confirmar",
    event_online: "En línea",
    event_in_person: "Presencial",
    event_mixed: "Presencial y en línea",
    event_cancelled: "Cancelado",
    event_postponed: "Aplazado",
    event_rescheduled: "Reprogramado",
    event_register: "Inscribirse",
    event_join_online: "Participar en línea",
    event_add_to_calendar: "Añadir al calendario",
    agenda_show_past: "Mostrar eventos pasados",
    agenda_hide_past: "Ocultar eventos pasados",
    agenda_none_upcoming: "No hay próximos eventos.",
    agenda_subscribe: "Suscribirse a este calendario",
    luma_register: "Inscribirse",
    contact_title: "Contacto",
    contact_intro: "Envíanos un mensaje.",
    contact_name: "Nombre",
    contact_first_name: "Nombre",
    contact_last_name: "Apellidos",
    contact_email: "Correo electrónico",
    contact_phone: "Teléfono",
    contact_subject: "Asunto",
    contact_message: "Mensaje",
    contact_optional: "(opcional)",
    contact_submit: "Enviar",
    contact_honeypot: "Deja este campo vacío",
    contact_needs_script: "Para enviar este formulario hace falta JavaScript, que protege contra el spam y está desactivado o bloqueado en tu navegador.",
    contact_thanks_title: "Gracias",
    contact_thanks_text: "Tu mensaje se ha enviado. Te responderemos lo antes posible.",
    contact_error_title: "No enviado",
    contact_error_text: "No se ha podido enviar tu mensaje. Vuelve atrás e inténtalo de nuevo.",
    contact_markdown_note: "El formulario de contacto está en la versión HTML de esta página.",
    subscribe_feed: "Suscribirse (canal Atom)",
    reading_time: "{n} min de lectura",
    months: [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    date_pattern: |d, m, y| format!("{d} de {m} de {y}"),
};

/// The interface text for a BCP 47 tag, chosen by its primary language
/// subtag alone (`nl-BE` gets the Dutch text), or `None` when vados has no
/// translation for that language.
fn translation(language: &str) -> Option<&'static UiText> {
    let primary = language.split('-').next().unwrap_or_default();
    match primary.to_ascii_lowercase().as_str() {
        "en" => Some(&EN),
        "nl" => Some(&NL),
        "de" => Some(&DE),
        "fr" => Some(&FR),
        "es" => Some(&ES),
        _ => None,
    }
}

/// Whether vados can write its interface text in `language`. `check` warns
/// when it cannot, since the site then falls back to English.
pub(crate) fn is_translated(language: &str) -> bool {
    translation(language).is_some()
}

/// The site language as Open Graph writes `og:locale`: `language_TERRITORY`.
/// A region subtag in the tag is used as it is (`nl-BE` gives `nl_BE`, and
/// `sr-Latn-RS` gives `sr_RS`); a bare language gets the territory it is
/// usually published from (`nl` gives `nl_NL`, `en` gives `en_US`, Open
/// Graph's own default). `None` for a language without one here, or a tag
/// that isn't a language: link previews then get no locale rather than an
/// invalid one, and `check` suggests adding a region.
pub(crate) fn og_locale(language: &str) -> Option<String> {
    let mut subtags = language.split(['-', '_']);
    let primary = subtags.next()?.to_ascii_lowercase();
    if !(2..=3).contains(&primary.len()) || !primary.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    // After the language come an optional script (four letters) and then
    // the region: two letters, or three digits, which Open Graph can't use.
    let subtags: Vec<&str> = subtags.take_while(|s| s.len() != 1).collect(); // a singleton starts extensions
    let region = subtags
        .iter()
        .find(|s| s.len() == 2 && s.bytes().all(|b| b.is_ascii_alphabetic()))
        .map(|s| s.to_ascii_uppercase());
    let traditional_chinese =
        primary == "zh" && subtags.iter().any(|s| s.eq_ignore_ascii_case("hant"));
    let territory = match region {
        Some(region) => region,
        None if traditional_chinese => String::from("TW"),
        None => DEFAULT_TERRITORIES
            .iter()
            .find(|(l, _)| *l == primary)
            .map(|(_, t)| String::from(*t))?,
    };
    Some(format!("{primary}_{territory}"))
}

/// The territory a bare language tag is taken to mean for `og:locale`.
/// Where a language is spoken in several, the one most sites in it come
/// from; a site elsewhere gives a region in its `language` (`pt-PT`, `en-GB`).
const DEFAULT_TERRITORIES: &[(&str, &str)] = &[
    ("af", "ZA"),
    ("bg", "BG"),
    ("ca", "ES"),
    ("cs", "CZ"),
    ("cy", "GB"),
    ("da", "DK"),
    ("de", "DE"),
    ("el", "GR"),
    ("en", "US"),
    ("es", "ES"),
    ("et", "EE"),
    ("eu", "ES"),
    ("fa", "IR"),
    ("fi", "FI"),
    ("fr", "FR"),
    ("fy", "NL"),
    ("ga", "IE"),
    ("gl", "ES"),
    ("he", "IL"),
    ("hi", "IN"),
    ("hr", "HR"),
    ("hu", "HU"),
    ("id", "ID"),
    ("is", "IS"),
    ("it", "IT"),
    ("ja", "JP"),
    ("ko", "KR"),
    ("lb", "LU"),
    ("lt", "LT"),
    ("lv", "LV"),
    ("mt", "MT"),
    ("nb", "NO"),
    ("nl", "NL"),
    ("nn", "NO"),
    ("pl", "PL"),
    ("pt", "BR"),
    ("ro", "RO"),
    ("ru", "RU"),
    ("sk", "SK"),
    ("sl", "SI"),
    ("sq", "AL"),
    ("sr", "RS"),
    ("sv", "SE"),
    ("th", "TH"),
    ("tr", "TR"),
    ("uk", "UA"),
    ("vi", "VN"),
    ("zh", "CN"),
];

/// The interface text for `language`, falling back to English.
pub(crate) fn ui_text(language: &str) -> &'static UiText {
    translation(language).unwrap_or(&EN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_subtags_and_case_are_ignored() {
        assert_eq!(ui_text("nl").skip_link, NL.skip_link);
        assert_eq!(ui_text("nl-BE").skip_link, NL.skip_link);
        assert_eq!(ui_text("NL").skip_link, NL.skip_link);
        assert_eq!(ui_text("fr-CA").skip_link, FR.skip_link);
    }

    #[test]
    fn dates_are_written_the_way_each_language_writes_them() {
        let date: PageDate = "2026-10-22T09:30".parse().unwrap();
        assert_eq!(ui_text("en").format_date(&date), "22 October 2026");
        assert_eq!(ui_text("nl").format_date(&date), "22 oktober 2026");
        assert_eq!(ui_text("de").format_date(&date), "22. Oktober 2026");
        assert_eq!(ui_text("fr").format_date(&date), "22 octobre 2026");
        assert_eq!(ui_text("es").format_date(&date), "22 de octubre de 2026");
        let first: PageDate = "2026-03-01".parse().unwrap();
        assert_eq!(ui_text("fr").format_date(&first), "1er mars 2026");
    }

    #[test]
    fn open_graph_locales_are_language_and_territory() {
        assert_eq!(og_locale("nl").as_deref(), Some("nl_NL"));
        assert_eq!(og_locale("en").as_deref(), Some("en_US"));
        assert_eq!(og_locale("NL-be").as_deref(), Some("nl_BE"));
        assert_eq!(og_locale("en_GB").as_deref(), Some("en_GB"));
        assert_eq!(og_locale("sr-Latn-RS").as_deref(), Some("sr_RS"));
        assert_eq!(og_locale("zh").as_deref(), Some("zh_CN"));
        assert_eq!(og_locale("zh-Hant").as_deref(), Some("zh_TW"));
        // A UN M.49 region has no Open Graph form: the default stands in.
        assert_eq!(og_locale("es-419").as_deref(), Some("es_ES"));
        // A singleton starts extensions, which hold no region.
        assert_eq!(og_locale("de-u-co-ph").as_deref(), Some("de_DE"));
        assert_eq!(og_locale("xh"), None);
        assert_eq!(og_locale("xh-ZA").as_deref(), Some("xh_ZA"));
        assert_eq!(og_locale(""), None);
        assert_eq!(og_locale("english"), None);
    }

    #[test]
    fn untranslated_language_falls_back_to_english() {
        assert!(!is_translated("pl"));
        assert_eq!(ui_text("pl").skip_link, EN.skip_link);
        assert!(is_translated("en-GB"));
    }
}
