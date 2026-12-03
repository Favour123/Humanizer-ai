use std::collections::HashMap;
use std::sync::LazyLock;

/// Morphological entry for an English verb.
#[derive(Debug, Clone, Copy)]
pub struct VerbForms {
    pub base: &'static str,
    pub past: &'static str,
    pub past_participle: &'static str,
    pub third_person: &'static str,
    pub gerund: &'static str,
    /// True if the verb commonly takes a direct object and supports clean passive conversion.
    pub transitive: bool,
}

/// Grammatical tense / inflection detected for a verb token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbInflection {
    Base,
    ThirdPersonSingular,
    Past,
    PastParticiple,
    Gerund,
}

/// Curated table of common English irregular verbs (plus key transitive academic/general verbs).
pub const IRREGULAR_VERBS: &[VerbForms] = &[
    VerbForms { base: "arise", past: "arose", past_participle: "arisen", third_person: "arises", gerund: "arising", transitive: false },
    VerbForms { base: "be", past: "was", past_participle: "been", third_person: "is", gerund: "being", transitive: false },
    VerbForms { base: "bear", past: "bore", past_participle: "borne", third_person: "bears", gerund: "bearing", transitive: true },
    VerbForms { base: "beat", past: "beat", past_participle: "beaten", third_person: "beats", gerund: "beating", transitive: true },
    VerbForms { base: "become", past: "became", past_participle: "become", third_person: "becomes", gerund: "becoming", transitive: false },
    VerbForms { base: "begin", past: "began", past_participle: "begun", third_person: "begins", gerund: "beginning", transitive: true },
    VerbForms { base: "bend", past: "bent", past_participle: "bent", third_person: "bends", gerund: "bending", transitive: true },
    VerbForms { base: "bind", past: "bound", past_participle: "bound", third_person: "binds", gerund: "binding", transitive: true },
    VerbForms { base: "bite", past: "bit", past_participle: "bitten", third_person: "bites", gerund: "biting", transitive: true },
    VerbForms { base: "blow", past: "blew", past_participle: "blown", third_person: "blows", gerund: "blowing", transitive: true },
    VerbForms { base: "break", past: "broke", past_participle: "broken", third_person: "breaks", gerund: "breaking", transitive: true },
    VerbForms { base: "bring", past: "brought", past_participle: "brought", third_person: "brings", gerund: "bringing", transitive: true },
    VerbForms { base: "broadcast", past: "broadcast", past_participle: "broadcast", third_person: "broadcasts", gerund: "broadcasting", transitive: true },
    VerbForms { base: "build", past: "built", past_participle: "built", third_person: "builds", gerund: "building", transitive: true },
    VerbForms { base: "burn", past: "burned", past_participle: "burned", third_person: "burns", gerund: "burning", transitive: true },
    VerbForms { base: "buy", past: "bought", past_participle: "bought", third_person: "buys", gerund: "buying", transitive: true },
    VerbForms { base: "cast", past: "cast", past_participle: "cast", third_person: "casts", gerund: "casting", transitive: true },
    VerbForms { base: "catch", past: "caught", past_participle: "caught", third_person: "catches", gerund: "catching", transitive: true },
    VerbForms { base: "choose", past: "chose", past_participle: "chosen", third_person: "chooses", gerund: "choosing", transitive: true },
    VerbForms { base: "come", past: "came", past_participle: "come", third_person: "comes", gerund: "coming", transitive: false },
    VerbForms { base: "cost", past: "cost", past_participle: "cost", third_person: "costs", gerund: "costing", transitive: false },
    VerbForms { base: "cut", past: "cut", past_participle: "cut", third_person: "cuts", gerund: "cutting", transitive: true },
    VerbForms { base: "deal", past: "dealt", past_participle: "dealt", third_person: "deals", gerund: "dealing", transitive: false },
    VerbForms { base: "dig", past: "dug", past_participle: "dug", third_person: "digs", gerund: "digging", transitive: true },
    VerbForms { base: "do", past: "did", past_participle: "done", third_person: "does", gerund: "doing", transitive: true },
    VerbForms { base: "draw", past: "drew", past_participle: "drawn", third_person: "draws", gerund: "drawing", transitive: true },
    VerbForms { base: "drink", past: "drank", past_participle: "drunk", third_person: "drinks", gerund: "drinking", transitive: true },
    VerbForms { base: "drive", past: "drove", past_participle: "driven", third_person: "drives", gerund: "driving", transitive: true },
    VerbForms { base: "eat", past: "ate", past_participle: "eaten", third_person: "eats", gerund: "eating", transitive: true },
    VerbForms { base: "fall", past: "fell", past_participle: "fallen", third_person: "falls", gerund: "falling", transitive: false },
    VerbForms { base: "feed", past: "fed", past_participle: "fed", third_person: "feeds", gerund: "feeding", transitive: true },
    VerbForms { base: "feel", past: "felt", past_participle: "felt", third_person: "feels", gerund: "feeling", transitive: false },
    VerbForms { base: "fight", past: "fought", past_participle: "fought", third_person: "fights", gerund: "fighting", transitive: true },
    VerbForms { base: "find", past: "found", past_participle: "found", third_person: "finds", gerund: "finding", transitive: true },
    VerbForms { base: "fly", past: "flew", past_participle: "flown", third_person: "flies", gerund: "flying", transitive: false },
    VerbForms { base: "forbid", past: "forbade", past_participle: "forbidden", third_person: "forbids", gerund: "forbidding", transitive: true },
    VerbForms { base: "forecast", past: "forecast", past_participle: "forecast", third_person: "forecasts", gerund: "forecasting", transitive: true },
    VerbForms { base: "forget", past: "forgot", past_participle: "forgotten", third_person: "forgets", gerund: "forgetting", transitive: true },
    VerbForms { base: "forgive", past: "forgave", past_participle: "forgiven", third_person: "forgives", gerund: "forgiving", transitive: true },
    VerbForms { base: "freeze", past: "froze", past_participle: "frozen", third_person: "freezes", gerund: "freezing", transitive: true },
    VerbForms { base: "get", past: "got", past_participle: "gotten", third_person: "gets", gerund: "getting", transitive: false },
    VerbForms { base: "give", past: "gave", past_participle: "given", third_person: "gives", gerund: "giving", transitive: true },
    VerbForms { base: "go", past: "went", past_participle: "gone", third_person: "goes", gerund: "going", transitive: false },
    VerbForms { base: "grow", past: "grew", past_participle: "grown", third_person: "grows", gerund: "growing", transitive: true },
    VerbForms { base: "have", past: "had", past_participle: "had", third_person: "has", gerund: "having", transitive: false },
    VerbForms { base: "hear", past: "heard", past_participle: "heard", third_person: "hears", gerund: "hearing", transitive: true },
    VerbForms { base: "hide", past: "hid", past_participle: "hidden", third_person: "hides", gerund: "hiding", transitive: true },
    VerbForms { base: "hit", past: "hit", past_participle: "hit", third_person: "hits", gerund: "hitting", transitive: true },
    VerbForms { base: "hold", past: "held", past_participle: "held", third_person: "holds", gerund: "holding", transitive: true },
    VerbForms { base: "hurt", past: "hurt", past_participle: "hurt", third_person: "hurts", gerund: "hurting", transitive: true },
    VerbForms { base: "keep", past: "kept", past_participle: "kept", third_person: "keeps", gerund: "keeping", transitive: true },
    VerbForms { base: "know", past: "knew", past_participle: "known", third_person: "knows", gerund: "knowing", transitive: true },
    VerbForms { base: "lay", past: "laid", past_participle: "laid", third_person: "lays", gerund: "laying", transitive: true },
    VerbForms { base: "lead", past: "led", past_participle: "led", third_person: "leads", gerund: "leading", transitive: true },
    VerbForms { base: "leave", past: "left", past_participle: "left", third_person: "leaves", gerund: "leaving", transitive: true },
    VerbForms { base: "lend", past: "lent", past_participle: "lent", third_person: "lends", gerund: "lending", transitive: true },
    VerbForms { base: "let", past: "let", past_participle: "let", third_person: "lets", gerund: "letting", transitive: false },
    VerbForms { base: "lie", past: "lay", past_participle: "lain", third_person: "lies", gerund: "lying", transitive: false },
    VerbForms { base: "light", past: "lit", past_participle: "lit", third_person: "lights", gerund: "lighting", transitive: true },
    VerbForms { base: "lose", past: "lost", past_participle: "lost", third_person: "loses", gerund: "losing", transitive: true },
    VerbForms { base: "make", past: "made", past_participle: "made", third_person: "makes", gerund: "making", transitive: true },
    VerbForms { base: "mean", past: "meant", past_participle: "meant", third_person: "means", gerund: "meaning", transitive: false },
    VerbForms { base: "meet", past: "met", past_participle: "met", third_person: "meets", gerund: "meeting", transitive: true },
    VerbForms { base: "overcome", past: "overcame", past_participle: "overcome", third_person: "overcomes", gerund: "overcoming", transitive: true },
    VerbForms { base: "pay", past: "paid", past_participle: "paid", third_person: "pays", gerund: "paying", transitive: true },
    VerbForms { base: "prove", past: "proved", past_participle: "proven", third_person: "proves", gerund: "proving", transitive: true },
    VerbForms { base: "put", past: "put", past_participle: "put", third_person: "puts", gerund: "putting", transitive: true },
    VerbForms { base: "read", past: "read", past_participle: "read", third_person: "reads", gerund: "reading", transitive: true },
    VerbForms { base: "rebuild", past: "rebuilt", past_participle: "rebuilt", third_person: "rebuilds", gerund: "rebuilding", transitive: true },
    VerbForms { base: "rewrite", past: "rewrote", past_participle: "rewritten", third_person: "rewrites", gerund: "rewriting", transitive: true },
    VerbForms { base: "ride", past: "rode", past_participle: "ridden", third_person: "rides", gerund: "riding", transitive: true },
    VerbForms { base: "ring", past: "rang", past_participle: "rung", third_person: "rings", gerund: "ringing", transitive: true },
    VerbForms { base: "rise", past: "rose", past_participle: "risen", third_person: "rises", gerund: "rising", transitive: false },
    VerbForms { base: "run", past: "ran", past_participle: "run", third_person: "runs", gerund: "running", transitive: true },
    VerbForms { base: "say", past: "said", past_participle: "said", third_person: "says", gerund: "saying", transitive: false },
    VerbForms { base: "see", past: "saw", past_participle: "seen", third_person: "sees", gerund: "seeing", transitive: true },
    VerbForms { base: "seek", past: "sought", past_participle: "sought", third_person: "seeks", gerund: "seeking", transitive: true },
    VerbForms { base: "sell", past: "sold", past_participle: "sold", third_person: "sells", gerund: "selling", transitive: true },
    VerbForms { base: "send", past: "sent", past_participle: "sent", third_person: "sends", gerund: "sending", transitive: true },
    VerbForms { base: "set", past: "set", past_participle: "set", third_person: "sets", gerund: "setting", transitive: true },
    VerbForms { base: "shake", past: "shook", past_participle: "shaken", third_person: "shakes", gerund: "shaking", transitive: true },
    VerbForms { base: "shoot", past: "shot", past_participle: "shot", third_person: "shoots", gerund: "shooting", transitive: true },
    VerbForms { base: "show", past: "showed", past_participle: "shown", third_person: "shows", gerund: "showing", transitive: true },
    VerbForms { base: "shut", past: "shut", past_participle: "shut", third_person: "shuts", gerund: "shutting", transitive: true },
    VerbForms { base: "sing", past: "sang", past_participle: "sung", third_person: "sings", gerund: "singing", transitive: true },
    VerbForms { base: "sink", past: "sank", past_participle: "sunk", third_person: "sinks", gerund: "sinking", transitive: false },
    VerbForms { base: "sit", past: "sat", past_participle: "sat", third_person: "sits", gerund: "sitting", transitive: false },
    VerbForms { base: "sleep", past: "slept", past_participle: "slept", third_person: "sleeps", gerund: "sleeping", transitive: false },
    VerbForms { base: "speak", past: "spoke", past_participle: "spoken", third_person: "speaks", gerund: "speaking", transitive: false },
    VerbForms { base: "spend", past: "spent", past_participle: "spent", third_person: "spends", gerund: "spending", transitive: true },
    VerbForms { base: "split", past: "split", past_participle: "split", third_person: "splits", gerund: "splitting", transitive: true },
    VerbForms { base: "spread", past: "spread", past_participle: "spread", third_person: "spreads", gerund: "spreading", transitive: true },
    VerbForms { base: "stand", past: "stood", past_participle: "stood", third_person: "stands", gerund: "standing", transitive: false },
    VerbForms { base: "steal", past: "stole", past_participle: "stolen", third_person: "steals", gerund: "stealing", transitive: true },
    VerbForms { base: "stick", past: "stuck", past_participle: "stuck", third_person: "sticks", gerund: "sticking", transitive: false },
    VerbForms { base: "strike", past: "struck", past_participle: "struck", third_person: "strikes", gerund: "striking", transitive: true },
    VerbForms { base: "swear", past: "swore", past_participle: "sworn", third_person: "swears", gerund: "swearing", transitive: false },
    VerbForms { base: "sweep", past: "swept", past_participle: "swept", third_person: "sweeps", gerund: "sweeping", transitive: true },
    VerbForms { base: "swim", past: "swam", past_participle: "swum", third_person: "swims", gerund: "swimming", transitive: false },
    VerbForms { base: "take", past: "took", past_participle: "taken", third_person: "takes", gerund: "taking", transitive: true },
    VerbForms { base: "teach", past: "taught", past_participle: "taught", third_person: "teaches", gerund: "teaching", transitive: true },
    VerbForms { base: "tear", past: "tore", past_participle: "torn", third_person: "tears", gerund: "tearing", transitive: true },
    VerbForms { base: "tell", past: "told", past_participle: "told", third_person: "tells", gerund: "telling", transitive: true },
    VerbForms { base: "think", past: "thought", past_participle: "thought", third_person: "thinks", gerund: "thinking", transitive: false },
    VerbForms { base: "throw", past: "threw", past_participle: "thrown", third_person: "throws", gerund: "throwing", transitive: true },
    VerbForms { base: "undergo", past: "underwent", past_participle: "undergone", third_person: "undergoes", gerund: "undergoing", transitive: true },
    VerbForms { base: "understand", past: "understood", past_participle: "understood", third_person: "understands", gerund: "understanding", transitive: true },
    VerbForms { base: "undertake", past: "undertook", past_participle: "undertaken", third_person: "undertakes", gerund: "undertaking", transitive: true },
    VerbForms { base: "wear", past: "wore", past_participle: "worn", third_person: "wears", gerund: "wearing", transitive: true },
    VerbForms { base: "win", past: "won", past_participle: "won", third_person: "wins", gerund: "winning", transitive: true },
    VerbForms { base: "withdraw", past: "withdrew", past_participle: "withdrawn", third_person: "withdraws", gerund: "withdrawing", transitive: true },
    VerbForms { base: "withhold", past: "withheld", past_participle: "withheld", third_person: "withholds", gerund: "withholding", transitive: true },
    VerbForms { base: "write", past: "wrote", past_participle: "written", third_person: "writes", gerund: "writing", transitive: true },
];

/// Regular transitive verbs frequently encountered in academic, scientific, technical, and professional prose.
pub const REGULAR_TRANSITIVE_VERBS: &[&str] = &[
    "accept", "achieve", "acquire", "adapt", "address", "adjust", "administer", "adopt", "advance",
    "affect", "allocate", "alter", "analyze", "analyse", "apply", "approve", "assess", "assign",
    "assist", "assume", "audit", "author", "avoid", "benchmark", "calculate", "calibrate",
    "capture", "categorize", "cause", "challenge", "change", "check", "clarify", "classify",
    "collect", "combine", "compare", "compile", "complete", "compose", "compute", "conclude",
    "conduct", "configure", "confirm", "connect", "consider", "construct", "consume", "contain",
    "control", "convert", "coordinate", "correct", "count", "create", "critique", "define",
    "deliver", "demonstrate", "deploy", "derive", "describe", "design", "detect", "determine",
    "develop", "diagnose", "direct", "discover", "discuss", "display", "distribute", "document",
    "draft", "edit", "eliminate", "employ", "enable", "encode", "encrypt", "enforce", "enhance",
    "ensure", "establish", "estimate", "evaluate", "examine", "execute", "expand", "explain",
    "explore", "export", "extract", "facilitate", "filter", "finalize", "fix", "follow",
    "formulate", "frame", "fund", "gather", "generate", "govern", "guide", "handle", "highlight",
    "identify", "illustrate", "implement", "import", "improve", "include", "incorporate",
    "increase", "indicate", "influence", "initiate", "inspect", "install", "integrate",
    "interpret", "introduce", "investigate", "isolate", "issue", "justify", "launch", "limit",
    "link", "list", "load", "locate", "log", "maintain", "manage", "map", "measure", "merge",
    "migrate", "minimize", "mitigate", "model", "modify", "monitor", "normalize", "note",
    "observe", "obtain", "offer", "omit", "operate", "optimize", "order", "organize", "outline",
    "package", "parse", "perform", "plan", "post", "predict", "prefer", "prepare", "present",
    "preserve", "prevent", "prioritize", "process", "produce", "program", "project", "promote",
    "propose", "protect", "provide", "publish", "purchase", "quantify", "query", "raise", "rank",
    "rate", "receive", "recognize", "recommend", "reconcile", "record", "recover", "reduce",
    "refactor", "refine", "reflect", "register", "regulate", "reject", "release", "remove",
    "render", "repair", "repeat", "replace", "replicate", "report", "represent", "request",
    "require", "research", "resolve", "respect", "restore", "restrict", "retain", "retrieve",
    "reveal", "review", "revise", "sample", "save", "scale", "scan", "schedule", "score", "screen",
    "secure", "segment", "select", "separate", "serve", "share", "shift", "simplify", "simulate",
    "solve", "sort", "specify", "stabilize", "standardize", "start", "state", "store",
    "streamline", "strengthen", "structure", "study", "submit", "summarize", "supply", "support",
    "survey", "sustain", "synthesize", "target", "test", "track", "train", "transfer", "transform",
    "translate", "transmit", "treat", "trigger", "trim", "update", "upgrade", "upload", "use",
    "utilize", "validate", "value", "verify", "view", "visualize", "weight",
];

/// Strictly intransitive or copular verbs that must NEVER be converted to passive voice.
pub const INTRANSITIVE_VERBS: &[&str] = &[
    "agree", "appear", "arrive", "be", "become", "belong", "coexist", "collapse", "come",
    "consist", "continue", "correspond", "decay", "decline", "depend", "die", "differ",
    "disappear", "emerge", "exist", "expire", "fail", "fall", "fluctuate", "go", "happen",
    "hesitate", "last", "laugh", "lie", "live", "occur", "participate", "pause", "persist",
    "prevail", "proceed", "react", "remain", "reside", "respond", "result", "return", "rise",
    "seem", "sit", "sleep", "smile", "stay", "succeed", "suffer", "survive", "talk", "travel",
    "vanish", "vary", "wait", "walk", "work",
];

static IRREGULAR_BY_BASE: LazyLock<HashMap<&'static str, VerbForms>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for v in IRREGULAR_VERBS {
        m.insert(v.base, *v);
    }
    m
});

static IRREGULAR_TO_BASE: LazyLock<HashMap<&'static str, (&'static str, VerbInflection)>> =
    LazyLock::new(|| {
        let mut m = HashMap::new();
        for v in IRREGULAR_VERBS {
            m.insert(v.base, (v.base, VerbInflection::Base));
            m.entry(v.third_person)
                .or_insert((v.base, VerbInflection::ThirdPersonSingular));
            m.entry(v.past).or_insert((v.base, VerbInflection::Past));
            m.entry(v.past_participle)
                .or_insert((v.base, VerbInflection::PastParticiple));
            m.entry(v.gerund)
                .or_insert((v.base, VerbInflection::Gerund));
        }
        m
    });

/// Return the past participle for a base English verb, handling irregular and regular rules.
pub fn past_participle(base: &str) -> String {
    let lower = base.to_ascii_lowercase();
    if let Some(forms) = IRREGULAR_BY_BASE.get(lower.as_str()) {
        return forms.past_participle.to_string();
    }
    regular_past(&lower)
}

/// Return the simple past form for a base English verb.
pub fn simple_past(base: &str) -> String {
    let lower = base.to_ascii_lowercase();
    if let Some(forms) = IRREGULAR_BY_BASE.get(lower.as_str()) {
        return forms.past.to_string();
    }
    regular_past(&lower)
}

/// Return the 3rd-person singular present tense form for a base verb.
pub fn third_person_singular(base: &str) -> String {
    let lower = base.to_ascii_lowercase();
    if let Some(forms) = IRREGULAR_BY_BASE.get(lower.as_str()) {
        return forms.third_person.to_string();
    }
    if lower.ends_with("ch")
        || lower.ends_with("sh")
        || lower.ends_with('s')
        || lower.ends_with('x')
        || lower.ends_with('z')
        || lower.ends_with('o')
    {
        format!("{lower}es")
    } else if lower.ends_with('y') && lower.len() > 1 && !is_vowel(lower.as_bytes()[lower.len() - 2]) {
        format!("{}ies", &lower[..lower.len() - 1])
    } else {
        format!("{lower}s")
    }
}

/// Return the gerund (-ing) form for a base English verb.
pub fn gerund(base: &str) -> String {
    let lower = base.to_ascii_lowercase();
    if let Some(forms) = IRREGULAR_BY_BASE.get(lower.as_str()) {
        return forms.gerund.to_string();
    }
    if lower.ends_with("ie") && lower.len() > 2 {
        format!("{}ying", &lower[..lower.len() - 2])
    } else if lower.ends_with('e') && !lower.ends_with("ee") && lower.len() > 2 {
        format!("{}ing", &lower[..lower.len() - 1])
    } else if should_double_final_consonant(&lower) {
        let last = lower.chars().last().unwrap();
        format!("{lower}{last}ing")
    } else {
        format!("{lower}ing")
    }
}

/// Inflect a base verb to match the requested `VerbInflection`.
pub fn inflect_verb(base: &str, inflection: VerbInflection) -> String {
    match inflection {
        VerbInflection::Base => base.to_ascii_lowercase(),
        VerbInflection::ThirdPersonSingular => third_person_singular(base),
        VerbInflection::Past => simple_past(base),
        VerbInflection::PastParticiple => past_participle(base),
        VerbInflection::Gerund => gerund(base),
    }
}

/// Attempt to lemmatize a verb token to `(base_form, inflection)`.
pub fn lemmatize_verb(word: &str) -> Option<(String, VerbInflection)> {
    let lower = word.to_ascii_lowercase();
    if let Some(&(base, infl)) = IRREGULAR_TO_BASE.get(lower.as_str()) {
        return Some((base.to_string(), infl));
    }

    if REGULAR_TRANSITIVE_VERBS.contains(&lower.as_str())
        || INTRANSITIVE_VERBS.contains(&lower.as_str())
    {
        return Some((lower, VerbInflection::Base));
    }

    // Try matching regular inflections against our known verb lists.
    for &candidate in REGULAR_TRANSITIVE_VERBS.iter().chain(INTRANSITIVE_VERBS.iter()) {
        if regular_past(candidate) == lower {
            return Some((candidate.to_string(), VerbInflection::Past));
        }
        if third_person_singular(candidate) == lower {
            return Some((candidate.to_string(), VerbInflection::ThirdPersonSingular));
        }
        if gerund(candidate) == lower {
            return Some((candidate.to_string(), VerbInflection::Gerund));
        }
    }

    None
}

/// Check if a base verb is known to be safe and transitive for passive voice conversion.
pub fn is_transitive_verb(base: &str) -> bool {
    let lower = base.to_ascii_lowercase();
    if INTRANSITIVE_VERBS.contains(&lower.as_str()) {
        return false;
    }
    if let Some(forms) = IRREGULAR_BY_BASE.get(lower.as_str()) {
        return forms.transitive;
    }
    REGULAR_TRANSITIVE_VERBS.contains(&lower.as_str())
}

/// Check if a word is very likely a past participle (used for disambiguating `'s` -> `has` and `'d` -> `had`).
pub fn is_past_participle(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();
    if lower == "been" || lower == "got" || lower == "gotten" || lower == "done" {
        return true;
    }
    if IRREGULAR_VERBS.iter().any(|v| v.past_participle == lower) {
        return true;
    }
    if lower.ends_with("ed") && lower.len() > 3 {
        // Exclude common adjectives ending in -ed that take "is" rather than "has".
        let adjectival_exceptions = [
            "tired", "excited", "interested", "bored", "worried", "concerned", "pleased",
            "surprised", "amazed", "confused", "crowded", "detailed", "limited", "related",
            "required", "needed", "expected", "supposed", "used", "based", "located", "designed",
            "intended", "aligned", "associated", "connected", "committed", "dedicated", "focused",
            "grounded", "motivated", "prepared", "qualified", "satisfied", "suited", "united",
            "broken", "closed", "open", "fixed", "locked", "finished", "ready",
        ];
        if !adjectival_exceptions.contains(&lower.as_str()) {
            return true;
        }
    }
    false
}

/// Simple heuristic to check whether a noun phrase head looks plural (for `was`/`were`, `is`/`are`).
pub fn is_plural_noun(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();
    let irregular_plurals = [
        "people", "children", "men", "women", "mice", "feet", "teeth", "geese", "data",
        "criteria", "phenomena", "analyses", "hypotheses", "theses", "indices", "matrices",
        "vertices", "bacteria", "media", "stimuli", "alumni", "foci", "we", "they", "you",
        "these", "those",
    ];
    if irregular_plurals.contains(&lower.as_str()) {
        return true;
    }
    let singular_s_words = [
        "analysis", "basis", "crisis", "thesis", "hypothesis", "process", "progress", "status",
        "focus", "consensus", "series", "species", "news", "physics", "mathematics", "economics",
        "statistics", "ethics", "politics", "bus", "gas", "class", "glass", "mass", "loss",
        "cross", "boss", "stress", "access", "address", "success", "business", "witness",
        "fitness", "awareness", "effectiveness", "robustness", "fairness", "this", "it", "he",
        "she", "us", "its", "his", "hers", "ours", "theirs", "is", "was", "has", "does",
    ];
    if singular_s_words.contains(&lower.as_str()) {
        return false;
    }
    lower.len() > 2 && lower.ends_with('s') && !lower.ends_with("ss") && !lower.ends_with("us")
}

/// Pluralize a singular English noun (used when matching plural inflection for noun synonyms).
pub fn pluralize_noun(word: &str) -> String {
    let lower = word.to_ascii_lowercase();
    if lower.ends_with('s')
        || lower.ends_with('x')
        || lower.ends_with('z')
        || lower.ends_with("ch")
        || lower.ends_with("sh")
    {
        format!("{lower}es")
    } else if lower.ends_with('y') && lower.len() > 1 && !is_vowel(lower.as_bytes()[lower.len() - 2]) {
        format!("{}ies", &lower[..lower.len() - 1])
    } else {
        format!("{lower}s")
    }
}

fn regular_past(lower: &str) -> String {
    if lower.ends_with('e') {
        format!("{lower}d")
    } else if lower.ends_with('y') && lower.len() > 1 && !is_vowel(lower.as_bytes()[lower.len() - 2]) {
        format!("{}ied", &lower[..lower.len() - 1])
    } else if should_double_final_consonant(lower) {
        let last = lower.chars().last().unwrap();
        format!("{lower}{last}ed")
    } else {
        format!("{lower}ed")
    }
}

fn should_double_final_consonant(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    if bytes.len() < 3 || bytes.len() > 5 {
        return false;
    }
    let last = bytes[bytes.len() - 1];
    let prev = bytes[bytes.len() - 2];
    let prev2 = bytes[bytes.len() - 3];
    let excluded = matches!(last, b'w' | b'x' | b'y');
    !excluded && !is_vowel(last) && is_vowel(prev) && !is_vowel(prev2)
}

fn is_vowel(b: u8) -> bool {
    matches!(b, b'a' | b'e' | b'i' | b'o' | b'u')
}
