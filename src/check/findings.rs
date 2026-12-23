//! What `check` reports: each finding's kind, severity, message and where
//! it is, and the report that collects them.

use std::fmt;

/// Whether a finding fails the check. Fixed policy, mirroring
/// `config.error_finding_kinds` in the spec: a finding is an error when it
/// breaks a stated invariant or when a real `generate` run would abort on
/// it; everything `generate` tolerates by skipping or degrading is a
/// warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        })
    }
}

/// What kind of problem was found. Each kind names one authoring mistake the
/// maintainer can act on; see `vados.allium`'s `FindingKind` enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingKind {
    GenerationFailed,
    SourceUnreadable,
    InvalidMermaidScript,
    EmptyMermaidDiagram,
    MermaidWithoutAlternativeText,
    MermaidDisabled,
    SiteConfigUnreadable,
    MenuUnreadable,
    PageConfigUnreadable,
    ImagesManifestUnreadable,
    UnrecognisedContentReference,
    MissingContentFile,
    TopLevelHeadingInContent,
    ExternalMenuLinkWithoutTitle,
    UnresolvedMenuLink,
    UnrecognisedSocialLinkIncomplete,
    DuplicateImageReference,
    ImageWithoutAlternativeText,
    UnknownPageImageReference,
    UnknownNotificationImageReference,
    MissingImageSourceFile,
    DeadInternalNotificationLink,
    MalformedLumaEventId,
    LumaEventWithoutTitle,
    DuplicateLumaEvent,
    MissingFaviconFile,
    UntranslatedInterfaceLanguage,
    LanguageWithoutOpenGraphLocale,
    UnreadablePageDate,
    UndatedPageInDateOrderedSection,
    MalformedSiteUrl,
    FeedWithoutSiteUrl,
    UndatedPageLeftOutOfFeed,
    PreviewImageWithoutSiteUrl,
    UnknownDefaultImageReference,
    UnknownAuthorLogoReference,
    OrganizationSettingsForPerson,
    DatedPageWithoutSummary,
    MissingStaticDir,
    StaticFileShadowedByPage,
    UnresolvedLatestSource,
    UnknownIcon,
    UnknownConfigKey,
    OutdatedBulmaStylesheet,
    OutdatedBulmaDependency,
    BulmaSassImport,
    InvalidColor,
    ColorsIgnored,
    EmptyFeed,
    UnresolvedSelectionSource,
    SpareTileLinkMatchesNoPage,
    NoindexedPageIsListed,
    InvalidEvent,
    SimilarTags,
    TagWithoutLetters,
    UnusableTagsPath,
    EventPriceIncomplete,
    EventSalesOpenAfterStart,
    EventWithoutSiteUrl,
    BrokenInternalLink,
    MissingLinkFragment,
    MissingAsset,
    BrokenExternalLink,
    BrokenContentLink,
    HeadersFileProblem,
    OutputUnreadable,
    SelectionDepthOfZero,
    CalendarFileCollision,
    ContactEndpointInvalid,
    ContactPathInvalid,
    ContactSettingIgnored,
    DuplicateContactField,
    ContactNameTwice,
    ContactRedirectNotAbsolute,
    ContactPageNoindexed,
    ContactWithoutTurnstile,
    ContactWorkerNotSetUp,
    VagueLinkText,
    LinkWithoutText,
    SkippedHeadingLevel,
    TableWithoutHeaderCells,
    MeaninglessAltText,
    LowContrastSocialIcon,
    LongSentence,
    LongParagraph,
    PageOverWeightBudget,
}

impl FindingKind {
    pub fn severity(self) -> Severity {
        use FindingKind::*;
        match self {
            GenerationFailed
            | SourceUnreadable
            | ImagesManifestUnreadable
            | MissingImageSourceFile
            | InvalidMermaidScript
            | SiteConfigUnreadable
            | MenuUnreadable
            | PageConfigUnreadable
            | UnrecognisedContentReference
            | ExternalMenuLinkWithoutTitle
            | UnrecognisedSocialLinkIncomplete
            | DuplicateImageReference
            | ImageWithoutAlternativeText
            | MalformedLumaEventId
            | LumaEventWithoutTitle
            | UnreadablePageDate
            | MalformedSiteUrl
            | FeedWithoutSiteUrl
            | OutdatedBulmaStylesheet
            | OutdatedBulmaDependency
            | InvalidColor
            | InvalidEvent
            | BrokenInternalLink
            | MissingLinkFragment
            | MissingAsset
            | ContactEndpointInvalid
            | ContactPathInvalid
            | OutputUnreadable => Severity::Error,
            EmptyMermaidDiagram
            | MermaidWithoutAlternativeText
            | MermaidDisabled
            | MissingContentFile
            | TopLevelHeadingInContent
            | UnresolvedMenuLink
            | UnknownPageImageReference
            | UnknownNotificationImageReference
            | DeadInternalNotificationLink
            | DuplicateLumaEvent
            | MissingFaviconFile
            | UntranslatedInterfaceLanguage
            | LanguageWithoutOpenGraphLocale
            | EventPriceIncomplete
            | SimilarTags
            | TagWithoutLetters
            | UnusableTagsPath
            | EventSalesOpenAfterStart
            | UndatedPageInDateOrderedSection
            | UndatedPageLeftOutOfFeed
            | PreviewImageWithoutSiteUrl
            | UnknownDefaultImageReference
            | UnknownAuthorLogoReference
            | OrganizationSettingsForPerson
            | DatedPageWithoutSummary
            | MissingStaticDir
            | StaticFileShadowedByPage
            | UnresolvedLatestSource
            | UnknownIcon
            | UnknownConfigKey
            | BulmaSassImport
            | ColorsIgnored
            | EmptyFeed
            | UnresolvedSelectionSource
            | SpareTileLinkMatchesNoPage
            | NoindexedPageIsListed
            | EventWithoutSiteUrl
            | BrokenExternalLink
            | BrokenContentLink
            | HeadersFileProblem
            | SelectionDepthOfZero
            | CalendarFileCollision
            | ContactSettingIgnored
            | DuplicateContactField
            | ContactNameTwice
            | ContactRedirectNotAbsolute
            | ContactPageNoindexed
            | ContactWithoutTurnstile
            | ContactWorkerNotSetUp
            | VagueLinkText
            | LinkWithoutText
            | SkippedHeadingLevel
            | TableWithoutHeaderCells
            | MeaninglessAltText
            | LowContrastSocialIcon
            | LongSentence
            | LongParagraph
            | PageOverWeightBudget => Severity::Warning,
        }
    }
}

impl fmt::Display for FindingKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use FindingKind::*;
        f.write_str(match self {
            UnknownConfigKey => "unknown configuration key",
            GenerationFailed => "generation failed",
            SourceUnreadable => "source directory could not be read",
            InvalidMermaidScript => "mermaidScript must name an HTTP(S) module or an existing root-relative file in staticDir",
            EmptyMermaidDiagram => "Mermaid diagram is empty",
            MermaidWithoutAlternativeText => "Mermaid diagram has no accTitle or accDescr text alternative",
            MermaidDisabled => "Mermaid rendering is disabled; this diagram will show as source code",
            SiteConfigUnreadable => "main.json could not be read",
            MenuUnreadable => "menu.json could not be read",
            PageConfigUnreadable => "page.json could not be read",
            ImagesManifestUnreadable => "images.json could not be read",
            UnrecognisedContentReference => {
                "content reference is not a Markdown file, an HTML file, or inline HTML"
            }
            MissingContentFile => "content file does not exist",
            TopLevelHeadingInContent => {
                "content has a top-level heading, a second one after the page title"
            }
            ExternalMenuLinkWithoutTitle => "external menu link has no title",
            UnresolvedMenuLink => "menu link matches no page",
            UnrecognisedSocialLinkIncomplete => {
                "unrecognised social provider is missing an icon, a color, or an accessible-name label"
            }
            DuplicateImageReference => "two images declare the same reference key",
            ImageWithoutAlternativeText => "image has no alternative text",
            UnknownPageImageReference => "page image reference matches no declared image",
            UnknownNotificationImageReference => {
                "notification image reference matches no declared image"
            }
            MissingImageSourceFile => "image source file does not exist",
            DeadInternalNotificationLink => "notification link matches no page",
            MalformedLumaEventId => "Luma event ID is not of the form evt-...",
            LumaEventWithoutTitle => "Luma event has no title",
            DuplicateLumaEvent => "the same Luma event is linked more than once on this page",
            MissingFaviconFile => "favicon file does not exist",
            UntranslatedInterfaceLanguage => {
                "vados has no interface text in the site language, so it falls back to English"
            }
            LanguageWithoutOpenGraphLocale => {
                "link previews get no og:locale, since vados doesn't know where the site language is usually spoken; give it with a region, such as xh-ZA"
            }
            UnreadablePageDate => "page date is not of the form YYYY-MM-DD or YYYY-MM-DDTHH:MM",
            UndatedPageInDateOrderedSection => {
                "page has no date, but its parent orders its children by date, so it is listed last"
            }
            MalformedSiteUrl => "site URL is not an absolute http(s) URL",
            FeedWithoutSiteUrl => {
                "page publishes a feed, but main.json has no usable siteUrl, so no feed is written"
            }
            UndatedPageLeftOutOfFeed => {
                "page has no date, so it is left out of its parent's feed"
            }
            PreviewImageWithoutSiteUrl => {
                "pages have images, but main.json has no usable siteUrl, so link previews show none"
            }
            UnknownDefaultImageReference => "default image reference matches no declared image",
            UnknownAuthorLogoReference => "author logo reference matches no declared image",
            OrganizationSettingsForPerson => {
                "only an organization has a logo or parent organization, so this is ignored; set the author's type to organization"
            }
            MissingStaticDir => "static directory does not exist",
            UnknownIcon => "icon is not a Material Design Icons name, so it is left out",
            OutdatedBulmaStylesheet => {
                "stylesheet loads Bulma before 1.0, which lacks the classes vados now lays pages out with"
            }
            BulmaSassImport => {
                "sass/main.scss loads Bulma with the deprecated @import; Bulma 1.0 is loaded with @use \"bulma/sass\" with (...)"
            }
            InvalidColor => {
                "colour is not a hex colour such as #00796b, so vados can't compile the stylesheet with it"
            }
            ColorsIgnored => {
                "colors only apply to the stylesheet vados compiles, which includeDefaultCss: false turns off"
            }
            OutdatedBulmaDependency => {
                "package.json asks for Bulma before 1.0, so the compiled stylesheet lacks the classes vados now lays pages out with"
            }
            UnresolvedLatestSource => "page shows the latest pages from a path that matches no page",
            StaticFileShadowedByPage => {
                "static file has the same path as a generated page, which replaces it"
            }
            EmptyFeed => "page publishes a feed, but no dated page matches it, so it has no entries",
            UnresolvedSelectionSource => {
                "a feed, agenda or search draws from a path that matches no page"
            }
            SpareTileLinkMatchesNoPage => "spare tile link matches no page",
            NoindexedPageIsListed => {
                "page is kept out of search engines but is still in a menu or side tiles; set \"listed\": false if that isn't meant"
            }
            InvalidEvent => "event is not valid, so it is left off the page",
            SimilarTags => {
                "these tags are probably meant to be one; write them the same way"
            }
            TagWithoutLetters => "tag has no letters or digits, so it is left out",
            UnusableTagsPath => {
                "tags.path is not a page path like /topics, so tag pages go to /topics"
            }
            EventPriceIncomplete => {
                "event gives a price without a currency, or a currency without a price, so search engines get neither"
            }
            EventSalesOpenAfterStart => "event's validFrom is after its start",
            EventWithoutSiteUrl => {
                "site has events or agendas, but main.json has no usable siteUrl, so no calendar files are written"
            }
            BrokenInternalLink => "link points at a page that was not generated",
            MissingLinkFragment => "link points at an anchor that isn't on the target page",
            MissingAsset => "page or stylesheet refers to a file that was not generated",
            BrokenExternalLink => "link to another site looks broken",
            BrokenContentLink => "content links to a page that doesn't exist",
            HeadersFileProblem => "_headers file has something a host may reject",
            OutputUnreadable => "generated site could not be read",
            SelectionDepthOfZero => "a feed, agenda or search with depth 0 selects no pages below its sources",
            CalendarFileCollision => {
                "event page's calendar file has the same address as an agenda's, which replaces it"
            }
            ContactEndpointInvalid => {
                "contact form has no usable endpoint, so it is left off its page"
            }
            ContactPathInvalid => "contact form page is not a path on the site, such as /contact",
            ContactSettingIgnored => "contact form setting doesn't apply to its backend and is ignored",
            DuplicateContactField => "contact form lists the same field twice; it is shown once",
            ContactNameTwice => "contact form asks for a name and for first or last name",
            ContactRedirectNotAbsolute => {
                "contact form hidden field holds a site path where form services expect a full address"
            }
            ContactPageNoindexed => "contact form page is kept out of search engines",
            ContactWithoutTurnstile => {
                "Cloudflare contact form has no Turnstile site key, so only the honeypot and rate limit stop spam"
            }
            ContactWorkerNotSetUp => "Cloudflare contact form's Worker doesn't look set up",
            VagueLinkText => {
                "link text doesn't say where the link goes, which screen reader users listing links need; name the destination"
            }
            LinkWithoutText => {
                "link has no text, so screen readers can only read out its address; give it text, an aria-label or an image with alternative text"
            }
            SkippedHeadingLevel => {
                "heading skips a level, which screen reader users navigating by heading take for missing content"
            }
            TableWithoutHeaderCells => {
                "table has no header cells (th), so screen readers can't say which column or row a cell is in"
            }
            MeaninglessAltText => "alternative text doesn't describe the image",
            LowContrastSocialIcon => "social icon hardly stands out from the navbar",
            LongSentence => {
                "sentence is very long, which is hard to follow for many readers; consider splitting it"
            }
            LongParagraph => {
                "paragraph is very long, a wall of text for many readers; consider splitting it"
            }
            PageOverWeightBudget => {
                "page weighs more than the pageWeightBudget set in main.json"
            }
            DatedPageWithoutSummary => {
                "dated page has no summary, so search engines and feeds have no description of it"
            }
        })
    }
}

/// One problem `check` found: a record, not an exception. Findings are
/// collected and carried to the end of the run, so finding one thing wrong
/// never prevents finding the next.
#[derive(Debug, Clone)]
pub struct Finding {
    pub kind: FindingKind,
    /// Where the maintainer should look: a file path, a page path or a url.
    pub location: String,
    /// The offending value, where naming it helps.
    pub detail: Option<String>,
}

impl Finding {
    pub fn severity(&self) -> Severity {
        self.kind.severity()
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:<7} {} ({}", self.severity(), self.kind, self.location)?;
        if let Some(detail) = &self.detail {
            write!(f, ", {}", detail)?;
        }
        write!(f, ")")
    }
}

/// Everything a check run found: the whole list, and the counts and verdict
/// derived from it.
pub struct CheckReport {
    pub findings: Vec<Finding>,
}

impl CheckReport {
    pub fn error_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity() == Severity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity() == Severity::Warning)
            .count()
    }

    /// The check passes exactly when nothing error-severity was found.
    /// Warnings are reported and counted but never change this.
    pub fn passed(&self) -> bool {
        self.error_count() == 0
    }
}
