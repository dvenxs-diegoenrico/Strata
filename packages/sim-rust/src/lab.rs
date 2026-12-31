//! Experiment Lab v1 (DESIGN §13). Pure, read-only helpers for "what if?" questions: a registry of
//! the rule layers (each one is a **mutator** that can be switched on or off), a spec grammar to
//! name a rule set, a `Metrics` snapshot of a world, helpers to run a seed, summarise a batch of
//! seeds, compare two batches under a headline, and a shareable code for a seed plus rule set.
//!
//! Nothing here changes the simulation: it only builds worlds through the public constructor and
//! reads them back. Everything is integer arithmetic, so results are identical on every platform.
use crate::campaign::{CampaignOptions, DeathCause, Difficulty};
use crate::demo_world::World;
use crate::reports::CAUSES;
use crate::wealth::wealth;

pub mod trial;

pub const DAYS_PER_YEAR: u32 = 336;
pub const FOUNDERS: u32 = 1_100;

/// One switchable rule layer.
pub struct Layer {
    pub name: &'static str,
    pub summary: &'static str,
    /// Layers that must be on for this one to work.
    pub requires: &'static [&'static str],
    get: fn(&CampaignOptions) -> bool,
    set: fn(&mut CampaignOptions, bool),
}

impl Layer {
    /// Turns this switch alone on or off. [`CampaignOptions::with`] also moves the rules it needs.
    pub fn switch(&self, options: &mut CampaignOptions, on: bool) {
        (self.set)(options, on);
    }
}

macro_rules! layer {
    ($name:literal, $field:ident, $summary:literal, [$($req:literal),*]) => {
        Layer {
            name: $name,
            summary: $summary,
            requires: &[$($req),*],
            get: |o| o.$field,
            set: |o, v| o.$field = v,
        }
    };
}

/// Every layer, in the order they were built (each only depends on earlier ones).
pub const LAYERS: &[Layer] = &[
    layer!("careers", careers, "Oficios con rangos, plazas y caída", []),
    layer!(
        "trade",
        trade,
        "Mercaderes y comercio marítimo de grano",
        ["careers"]
    ),
    layer!("state", state, "Tesorerías, gravámenes y obras", []),
    layer!(
        "justice",
        justice,
        "Hurto, evasión, guardia y multas",
        ["state"]
    ),
    layer!(
        "rumors",
        rumors,
        "Sospechas y rumores por la red de opiniones",
        ["justice"]
    ),
    layer!(
        "unrest",
        unrest,
        "Descontento, protestas y motines",
        ["state"]
    ),
    layer!(
        "polity",
        polity,
        "Gobernantes, legitimidad y ley del gravamen",
        ["unrest"]
    ),
    layer!(
        "council",
        council,
        "Grupos de interés, estatutos y vías de ley",
        ["polity"]
    ),
    layer!(
        "rebellion",
        rebellion,
        "Rebelión y guerra civil",
        ["council"]
    ),
    layer!(
        "diplomacy",
        diplomacy,
        "Relaciones, pactos y guerra entre pueblos",
        ["polity"]
    ),
    layer!(
        "migration",
        migration,
        "Emigración de hogares en crisis",
        []
    ),
    layer!(
        "funerals",
        funerals,
        "Funerales, biografías y renombre familiar",
        []
    ),
    layer!(
        "floods",
        floods,
        "Crecidas con pronóstico, urgencia y diques",
        []
    ),
    layer!(
        "spoilage",
        spoilage,
        "Deterioro mensual del grano almacenado",
        []
    ),
    layer!(
        "epidemics",
        epidemics,
        "Brotes SIR con aviso y cuarentena",
        []
    ),
    layer!(
        "volcano",
        volcano,
        "Volcán con señales, evacuación y ceniza fértil",
        []
    ),
    layer!(
        "fire",
        fire,
        "Incendios con aviso, cortafuegos y años secos",
        []
    ),
    layer!(
        "damage",
        damage,
        "Campos y casas destruidos, reconstrucción y brazos enfermos",
        []
    ),
    layer!(
        "aftermath",
        aftermath,
        "Resentimiento, socorro aliado, huida y contagio por mar tras los desastres",
        []
    ),
    layer!(
        "economy",
        economy,
        "Cosecha ajustada al consumo, suelo de precio relativo y graneros con tope",
        []
    ),
    layer!(
        "traits",
        traits,
        "Un rasgo fijo por pueblo, legitimidad que cae por hambre, guerra y recaudación, diques por IA",
        []
    ),
    layer!(
        "era_rules",
        era_rules,
        "Leyes, sucesos de facción y modificadores de la era (data/era_rules)",
        ["council"]
    ),
    layer!(
        "codes",
        codes,
        "El estatuto de obras del concejo cambia el riesgo de incendio y el ritmo de la reconstrucción",
        []
    ),
    layer!(
        "discoveries",
        discoveries,
        "Técnicas que cada pueblo domina o pierde según quién las practica, y eras con su nombre; fuera de «all» hasta calibrarla",
        ["careers"]
    ),
    layer!(
        "land",
        land,
        "Oficios de la tierra (labranza, pastoreo, pesca, bosque, minería) según el terreno",
        ["careers"]
    ),
    layer!(
        "offices",
        offices,
        "Oficios del Estado y de la Fuerza (guardia, recaudación, milicia...) con plazas por pueblo",
        ["land"]
    ),
    layer!(
        "later_eras",
        later_eras,
        "Técnicas tardías (imprenta, vapor, banca, electricidad...) y requisitos de las eras 4 a 7",
        ["discoveries"]
    ),
    layer!(
        "letters",
        letters,
        "Escalera de las letras: quién sabe leer, rangos que lo piden, archivos que arden, gacetas contra bulos",
        ["discoveries"]
    ),
    layer!(
        "politics",
        politics,
        "Quien gobierna lleva al concejo lo que quiere su grupo: los pueblos acaban con leyes distintas",
        ["council"]
    ),
    layer!(
        "learned_health",
        learned_health,
        "Saber leer cura: los lectores suman saber médico y las madres que leen pierden menos hijos",
        ["letters"]
    ),
    layer!(
        "treasury",
        treasury,
        "El descontento cuenta el gravamen que paga la calle, no el de los más ricos",
        ["state"]
    ),
    layer!(
        "posito",
        posito,
        "Pósitos: cada pueblo guarda grano en los años buenos y da pan a quien no puede pagarlo",
        []
    ),
    layer!(
        "hamlets",
        hamlets,
        "Aldeas: un pueblo sin sitio funda una aldea en su tierra libre y gana casas",
        []
    ),
    layer!(
        "building",
        building,
        "Obras de pago: el hogar que estrena casa paga su obra a la casa del pueblo",
        []
    ),
    layer!(
        "husbandry",
        husbandry,
        "Ganadería: los rebaños dan comida cada mes y carne en las hambrunas",
        []
    ),
    layer!(
        "wounds",
        wounds,
        "Heridos: quien sobrevive a un incendio o al volcán puede quedar herido",
        []
    ),
    layer!(
        "largesse",
        largesse,
        "Quien sube al gobierno por herencia o designación abre el pósito y perdona el gravamen de la calle",
        ["polity"]
    ),
    layer!(
        "charters",
        charters,
        "Cartas de pueblo: una aldea crecida se separa y pasa a ser un pueblo más (hasta 12)",
        ["hamlets"]
    ),
    layer!(
        "ecology",
        ecology,
        "Ecología viva: la pesca y los montes se regeneran despacio y se agotan si se abusa de ellos",
        []
    ),
    layer!(
        "districts",
        districts,
        "Comarcas: un pueblo y los que nacen de él no se hacen la guerra, comparten el riesgo de desastres y heredan las leyes",
        ["charters"]
    ),
    layer!(
        "indexation",
        indexation,
        "Moneda por cabeza: el suelo del pan, las exenciones y los costes siguen la moneda que toca a cada vecino",
        ["state", "economy"]
    ),
    layer!(
        "empty_hamlets",
        empty_hamlets,
        "Aldeas vacías: cuando un pueblo encoge, también se quedan vacías casas de sus aldeas",
        ["hamlets"]
    ),
    layer!(
        "mint",
        mint,
        "Acuñación: un gobernante sin tesorería acuña moneda para el socorro y el pan sube para todos",
        ["state", "economy"]
    ),
    layer!(
        "price_signal",
        price_signal,
        "Precio que mide los días de grano que quedan, no el calendario; fuera de «all» hasta calibrarla",
        ["economy"]
    ),
    layer!(
        "diseases",
        diseases,
        "Enfermedades con nombre: viruela, disentería, tercianas, peste y pulmonía, cada una con su causa",
        ["epidemics"]
    ),
    layer!(
        "climate",
        climate,
        "Ciclos del clima: años de lluvias, años corrientes y años secos que llegan juntos a toda la isla",
        []
    ),
    layer!(
        "diet",
        diet,
        "Dieta: el pescado, la leche y la carne de cada mesa cambian la salud, los nacimientos y la talla de los hijos",
        []
    ),
    layer!(
        "credit",
        credit,
        "Crédito y deuda: el hogar con hambre toma fiado el pan de los ricos o de la tesorería, paga con interés o es embargado",
        []
    ),
    layer!(
        "choices",
        choices,
        "Decisiones: cada año y cada encrucijada los decide una persona, y si es la que sigues, te pregunta",
        []
    ),
    layer!(
        "necessity",
        necessity,
        "Necesidad: quien decide qué hacer esa semana siente el hambre de su casa, no solo la suya",
        []
    ),
    layer!(
        "hands",
        hands,
        "Brazos: los trabajadores de cada pueblo se reparten entre campo, mar, monte, obras y guardia, y quien gobierna los mueve",
        ["justice", "polity", "ecology"]
    ),
    layer!(
        "posts",
        posts,
        "Cargos: cada área del pueblo la lleva una persona con nombre, elegida por quien gobierna",
        ["hands"]
    ),
    layer!(
        "goods",
        goods,
        "Productos: nadie vende nada al principio; cada casa y cada pueblo aprenden a su paso a hacer pan, harina y cerveza",
        ["hands", "discoveries", "letters", "economy"]
    ),
    layer!(
        "promotions",
        promotions,
        "Ascensos: cada plaza la da quien manda en el oficio, según el mérito, su carácter y lo que piensan los compañeros",
        ["careers"]
    ),
    layer!(
        "surprises",
        surprises,
        "Sorpresas: sospechas, gravamen, vecinos con hambre, marcharse y alzamientos se deciden persona a persona",
        ["choices"]
    ),
    layer!(
        "temper",
        temper,
        "Codicia y prudencia: no se fía pan si el granero está bajo, el codicioso cobra usura, el justo no, y el orgulloso tarda en pedir",
        ["credit"]
    ),
    layer!(
        "provision",
        provision,
        "Abasto: el pueblo sin grano lo compra a otros; los propietarios con el negocio, el pueblo con una derrama a los ricos, los devotos con limosnas",
        ["state", "polity"]
    ),
    layer!(
        "drive",
        drive,
        "Empeño: se trabaja por necesidad y ambición; y se gasta cuando la bolsa está llena; vivir cómodo alegra, y nada más",
        []
    ),
    layer!(
        "era_steps",
        era_steps,
        "Eras una a una: la isla vive cada era unos años antes de entrar en la siguiente",
        ["discoveries"]
    ),
    layer!(
        "holdings",
        holdings,
        "Propiedad: cada campo y cada casa tiene dueño, y cada familia empieza con la tierra que pisa",
        ["hands", "building", "ecology"]
    ),
    layer!(
        "deals",
        deals,
        "Tratos: a quien sigues se le pregunta por las ofertas y los alquileres que se deben",
        ["holdings", "choices"]
    ),
    layer!(
        "landlords",
        landlords,
        "Deudas viejas: cada dueño acaba a su manera con un alquiler que se debe desde hace mucho",
        ["holdings"]
    ),
    layer!(
        "lodgers",
        lodgers,
        "Quien vive acogido cuenta en la casa a la que se mudan los suyos: nunca tres familias bajo un techo",
        ["holdings"]
    ),
    layer!(
        "bosses",
        bosses,
        "Jefes: las familias pueden tener un taller, y cada cual lo lleva y trata a su gente a su manera",
        ["goods", "holdings"]
    ),
    layer!(
        "daily_bread",
        daily_bread,
        "Pan del día: sueldos a la medida del pueblo, quien está sano trabaja si en casa hay hambre grave, y ninguna renta de campo se cobra del pan",
        []
    ),
    layer!(
        "psyche",
        psyche,
        "Mente: carácter, sentimientos y recuerdos de cada vecino, movidos por lo que les pasa",
        []
    ),
    layer!(
        "childhood",
        childhood,
        "Infancia: una vida puede seguirse desde la cuna, y los niños hacen amigos y rivales jugando",
        ["choices", "careers", "letters"]
    ),
    layer!(
        "ties",
        ties,
        "Lazos: a quién se visita, qué se hace con esa persona y cuánto dura una amistad",
        []
    ),
    layer!(
        "survival",
        survival,
        "Buscarse la vida: lo que cada cual sabe, por don, práctica y carácter, para comer cuando no hay pan en casa",
        []
    ),
    layer!(
        "refuge",
        refuge,
        "Acogida: familia, vecinos y casa del pueblo para quien no tiene quien le mantenga",
        ["state", "polity"]
    ),
    layer!(
        "childhood_surprises",
        childhood_surprises,
        "Sorpresas de la infancia: una enfermedad en casa, una culpa ajena, un reto, quien se burla y un amigo que se va",
        ["childhood"]
    ),
    layer!(
        "remembrance",
        remembrance,
        "Días de recuerdo: cada pueblo guarda el día de sus peores calamidades mientras quede quien las recuerde",
        []
    ),
    layer!(
        "customs",
        customs,
        "Costumbres: quien vio pasar hambre pone cada año una mesa, y la pagan las casas que lo aprecian",
        []
    ),
    layer!(
        "lore",
        lore,
        "Saber de todos los oficios: quien labra, extrae, navega o juzga también enseña a su pueblo",
        ["discoveries", "land"]
    ),
    layer!(
        "fish_trade",
        fish_trade,
        "Pescado con dueño: la pesca es de quien la saca, que la come, la vende en la orilla y, con puestos, a los tenderos",
        ["land"]
    ),
    layer!(
        "minors",
        minors,
        "Los menores y la ley: a veces un menor se lleva algo pequeño, por un motivo que se cuenta, y la ley le responde según su edad",
        ["justice", "rumors"]
    ),
    layer!(
        "fish_road",
        fish_road,
        "El pescado por el camino: los tenderos de un pueblo van a comprarlo a la orilla de otro de su isla donde es más barato",
        ["fish_trade"]
    ),
];

impl CampaignOptions {
    pub const NONE: Self = Self {
        careers: false,
        trade: false,
        state: false,
        justice: false,
        rumors: false,
        unrest: false,
        polity: false,
        council: false,
        rebellion: false,
        diplomacy: false,
        migration: false,
        funerals: false,
        floods: false,
        spoilage: false,
        epidemics: false,
        volcano: false,
        fire: false,
        damage: false,
        aftermath: false,
        economy: false,
        traits: false,
        era_rules: false,
        discoveries: false,
        land: false,
        offices: false,
        later_eras: false,
        letters: false,
        politics: false,
        learned_health: false,
        treasury: false,
        posito: false,
        hamlets: false,
        building: false,
        husbandry: false,
        wounds: false,
        largesse: false,
        charters: false,
        districts: false,
        empty_hamlets: false,
        indexation: false,
        ecology: false,
        mint: false,
        price_signal: false,
        diseases: false,
        climate: false,
        diet: false,
        credit: false,
        choices: false,
        necessity: false,
        hands: false,
        posts: false,
        goods: false,
        promotions: false,
        surprises: false,
        temper: false,
        provision: false,
        psyche: false,
        childhood: false,
        childhood_surprises: false,
        drive: false,
        era_steps: false,
        holdings: false,
        deals: false,
        landlords: false,
        lodgers: false,
        remembrance: false,
        bosses: false,
        daily_bread: false,
        customs: false,
        ties: false,
        survival: false,
        refuge: false,
        lore: false,
        fish_trade: false,
        minors: false,
        fish_road: false,
        codes: false,
    };
    /// Every calibrated layer. `price_signal` stays out until calibrated (PROGRESS.md).
    pub const ALL: Self = Self {
        careers: true,
        trade: true,
        state: true,
        justice: true,
        rumors: true,
        unrest: true,
        polity: true,
        council: true,
        rebellion: true,
        diplomacy: true,
        migration: true,
        funerals: true,
        floods: true,
        spoilage: true,
        epidemics: true,
        volcano: true,
        fire: true,
        damage: true,
        aftermath: true,
        economy: true,
        traits: true,
        discoveries: true,
        later_eras: true,
        letters: true,
        politics: true,
        learned_health: true,
        treasury: true,
        posito: true,
        hamlets: true,
        building: true,
        husbandry: true,
        wounds: true,
        largesse: true,
        empty_hamlets: true,
        indexation: true,
        ecology: true,
        diseases: true,
        climate: true,
        diet: true,
        credit: true,
        temper: true,
        provision: true,
        necessity: true,
        drive: true,
        era_steps: true,
        hands: true,
        goods: true,
        choices: true,
        surprises: true,
        promotions: true,
        childhood: true,
        childhood_surprises: true,
        holdings: true,
        deals: true,
        landlords: true,
        lodgers: true,
        remembrance: true,
        bosses: true,
        daily_bread: true,
        fish_trade: true,
        posts: true,
        psyche: true,
        ties: true,
        survival: true,
        refuge: true,
        land: true,
        offices: true,
        lore: true,
        codes: true,
        charters: true,
        districts: true,
        mint: true,
        era_rules: true,
        ..Self::NONE
    };

    pub fn has(&self, name: &str) -> bool {
        LAYERS
            .iter()
            .find(|l| l.name == name)
            .is_some_and(|l| (l.get)(self))
    }

    /// Names of the layers that are on, in build order.
    pub fn names(&self) -> Vec<&'static str> {
        LAYERS
            .iter()
            .filter(|l| (l.get)(self))
            .map(|l| l.name)
            .collect()
    }

    /// Switch a layer on (pulling in what it requires) or off (switching off what requires it).
    pub fn with(mut self, name: &str, on: bool) -> Result<Self, String> {
        let layer = LAYERS
            .iter()
            .find(|l| l.name == name)
            .ok_or_else(|| format!("Regla desconocida: {name}"))?;
        (layer.set)(&mut self, on);
        if on {
            for req in layer.requires {
                self = self.with(req, true)?;
            }
        } else {
            for other in LAYERS.iter().filter(|l| l.requires.contains(&name)) {
                self = self.with(other.name, false)?;
            }
        }
        Ok(self)
    }
}

/// Parse a rule set: `all`, `none`, `game` (what a new game starts with) or comma-separated layers;
/// `-name` removes one (and whatever needs it), `+name` or a bare name adds one (and whatever it
/// needs). Items apply left to right.
pub fn parse_rules(spec: &str) -> Result<CampaignOptions, String> {
    let mut options = CampaignOptions::NONE;
    for item in spec.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        options = match item {
            "all" => CampaignOptions::ALL,
            "game" => CampaignOptions::GAME,
            "none" => CampaignOptions::NONE,
            _ => match item.strip_prefix('-') {
                Some(name) => options.with(name, false)?,
                None => options.with(item.trim_start_matches('+'), true)?,
            },
        };
    }
    Ok(options)
}

/// A short code for a seed and rule set (DESIGN §13.5): `STRATA-<seed hex>-<LAYERS>`.
pub fn share_code(seed: u32, options: &CampaignOptions) -> String {
    let rules = if *options == CampaignOptions::NONE {
        "NONE".to_string()
    } else if *options == CampaignOptions::ALL {
        "ALL".to_string()
    } else {
        options.names().join("+").to_uppercase()
    };
    format!("STRATA-{seed:X}-{rules}")
}

pub fn parse_share_code(code: &str) -> Result<(u32, CampaignOptions), String> {
    let mut parts = code.splitn(3, '-');
    if parts.next() != Some("STRATA") {
        return Err("Código inválido: debe empezar por STRATA.".into());
    }
    let seed = parts
        .next()
        .and_then(|s| u32::from_str_radix(s, 16).ok())
        .ok_or("Código inválido: semilla.")?;
    let rules = parts.next().ok_or("Código inválido: reglas.")?;
    let spec = match rules {
        "ALL" => "all".to_string(),
        "NONE" => "none".to_string(),
        other => other.to_lowercase().replace('+', ","),
    };
    Ok((seed, parse_rules(&spec)?))
}

/// Everything the Lab compares between worlds, as integers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Metrics {
    pub population: u64,
    pub births: u64,
    pub deaths: u64,
    pub deaths_by_cause: [u64; 8],
    pub gini_permille: u64,
    pub top10_percent: u64,
    pub median_wealth: u64,
    pub treasuries: u64,
    pub thefts: u64,
    pub riots: u64,
    pub risings: u64,
    pub war_dead: u64,
    pub wars: u64,
    pub pacts: u64,
    pub migrants: u64,
    pub funerals: u64,
    pub floods: u64,
    pub grain_spoiled: u64,
    pub epidemic_dead: u64,
    pub epidemic_infected: u64,
    pub eruptions: u64,
    pub eruption_dead: u64,
    pub fires: u64,
    pub fire_dead: u64,
    pub homes_destroyed: u64,
    pub harvest_lost: u64,
    pub relief_grain: u64,
    pub imported_outbreaks: u64,
    pub events: u64,
}

impl Metrics {
    pub fn of(world: &World) -> Self {
        let mut m = Self {
            population: world.population() as u64,
            births: u64::from(world.births()),
            deaths: u64::from(world.deaths()),
            ..Self::default()
        };
        let Some(c) = world.campaign() else {
            return m;
        };
        for (id, person) in world.people() {
            if person.died.is_some() {
                if let Some(cause) = c.life(id).and_then(|l| l.death) {
                    if let Some(slot) = CAUSES.iter().position(|&k| k == cause) {
                        m.deaths_by_cause[slot] += 1;
                    }
                }
            }
        }
        let w = wealth(world);
        m.gini_permille = u64::from(w.gini_permille);
        m.top10_percent = u64::from(w.top10_percent);
        m.median_wealth = w.median;
        m.treasuries = w.treasury_coins;
        m.thefts = u64::from(c.justice_totals().thefts);
        m.riots = u64::from(c.unrest_totals().riots);
        m.risings = u64::from(c.rebellion_totals().risings);
        let foreign = c.diplomacy_totals();
        m.war_dead = u64::from(c.rebellion_totals().dead + foreign.dead);
        m.wars = u64::from(foreign.wars);
        m.pacts = u64::from(foreign.pacts_signed);
        m.migrants = u64::from(c.migration_totals().people);
        m.funerals = u64::from(c.funeral_totals().held);
        m.floods = u64::from(c.flood_totals().floods);
        m.grain_spoiled = (0..crate::demo_world::TOWN_COUNT)
            .map(|t| c.grain_spoiled(t))
            .sum();
        m.epidemic_dead = u64::from(c.epidemic_totals().dead);
        m.epidemic_infected = u64::from(c.epidemic_totals().infected);
        m.eruptions = u64::from(c.volcano_totals().eruptions);
        m.eruption_dead = u64::from(c.volcano_totals().dead);
        m.fires = u64::from(c.fire_totals().fires);
        m.fire_dead = u64::from(c.fire_totals().dead);
        m.homes_destroyed = u64::from(c.damage_totals().homes_destroyed);
        m.harvest_lost = c.damage_totals().harvest_lost;
        m.relief_grain = c.aftermath_totals().relief_grain;
        m.imported_outbreaks = u64::from(c.aftermath_totals().imported_outbreaks);
        m.events = c.events().count() as u64;
        m
    }

    /// Named values, in a fixed order, for tables and statistics.
    pub fn fields(&self) -> Vec<(&'static str, u64)> {
        let hunger = CAUSES
            .iter()
            .position(|&k| k == DeathCause::Hunger)
            .unwrap_or(3);
        vec![
            ("población", self.population),
            ("nacimientos", self.births),
            ("muertes", self.deaths),
            ("muertes por hambre", self.deaths_by_cause[hunger]),
            ("muertes de guerra", self.war_dead),
            ("Gini (‰)", self.gini_permille),
            ("10 % superior (%)", self.top10_percent),
            ("riqueza mediana", self.median_wealth),
            ("tesorerías", self.treasuries),
            ("hurtos", self.thefts),
            ("motines", self.riots),
            ("rebeliones", self.risings),
            ("guerras", self.wars),
            ("pactos", self.pacts),
            ("emigrantes", self.migrants),
            ("funerales", self.funerals),
            ("crecidas", self.floods),
            ("grano podrido", self.grain_spoiled),
            ("contagiados", self.epidemic_infected),
            ("muertos por epidemia", self.epidemic_dead),
            ("erupciones", self.eruptions),
            ("muertos por erupción", self.eruption_dead),
            ("incendios", self.fires),
            ("muertos por incendio", self.fire_dead),
            ("casas destruidas", self.homes_destroyed),
            ("cosecha perdida", self.harvest_lost),
            ("grano de socorro", self.relief_grain),
            ("brotes por mar", self.imported_outbreaks),
            ("eventos", self.events),
        ]
    }
}

pub fn build(seed: u32, difficulty: Difficulty, options: CampaignOptions) -> World {
    World::new_campaign_with_options(seed, FOUNDERS, difficulty, options)
}

pub fn run_world(seed: u32, years: u32, difficulty: Difficulty, options: CampaignOptions) -> World {
    let mut world = build(seed, difficulty, options);
    world.last_at_least(years).expect("a campaign at day 0");
    for _ in 0..years * DAYS_PER_YEAR {
        world.advance_day();
    }
    world
}

pub fn run_metrics(
    seed: u32,
    years: u32,
    difficulty: Difficulty,
    options: CampaignOptions,
) -> Metrics {
    Metrics::of(&run_world(seed, years, difficulty, options))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stat {
    pub name: &'static str,
    pub mean: u64,
    pub min: u64,
    pub max: u64,
}

/// Mean (rounded down), minimum and maximum of every metric over a batch.
pub fn summarize(batch: &[Metrics]) -> Vec<Stat> {
    let n = batch.len().max(1) as u64;
    let columns: Vec<Vec<(&'static str, u64)>> = batch.iter().map(Metrics::fields).collect();
    let Some(first) = columns.first() else {
        return Vec::new();
    };
    (0..first.len())
        .map(|i| {
            let values = columns.iter().map(|c| c[i].1);
            Stat {
                name: first[i].0,
                mean: values.clone().sum::<u64>() / n,
                min: values.clone().min().unwrap_or(0),
                max: values.max().unwrap_or(0),
            }
        })
        .collect()
}

/// A twin run: the same seed under two rule sets, sampled each year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Twin {
    pub a: Vec<Metrics>,
    pub b: Vec<Metrics>,
    /// First year (1-based) in which the two worlds differ in population or deaths.
    pub diverged: Option<u32>,
}

pub fn twin(
    seed: u32,
    years: u32,
    difficulty: Difficulty,
    a: CampaignOptions,
    b: CampaignOptions,
) -> Twin {
    let (mut wa, mut wb) = (build(seed, difficulty, a), build(seed, difficulty, b));
    let (mut series_a, mut series_b) = (Vec::new(), Vec::new());
    let mut diverged = None;
    for year in 1..=years {
        for _ in 0..DAYS_PER_YEAR {
            wa.advance_day();
            wb.advance_day();
        }
        let (ma, mb) = (Metrics::of(&wa), Metrics::of(&wb));
        if diverged.is_none() && (ma.population != mb.population || ma.deaths != mb.deaths) {
            diverged = Some(year);
        }
        series_a.push(ma);
        series_b.push(mb);
    }
    Twin {
        a: series_a,
        b: series_b,
        diverged,
    }
}

/// Headline sentences comparing two batches: the metrics that moved most (by relative change in
/// the means, at least `threshold_percent`), biggest first, at most `limit`.
pub fn headline(
    control: &[Metrics],
    variant: &[Metrics],
    threshold_percent: u64,
    limit: usize,
) -> Vec<String> {
    let (a, b) = (summarize(control), summarize(variant));
    let mut moves: Vec<(u64, String)> = a
        .iter()
        .zip(&b)
        .filter_map(|(x, y)| {
            let base = x.mean.max(1);
            let change = y.mean.abs_diff(x.mean) * 100 / base;
            (change >= threshold_percent && x.mean.max(y.mean) >= 5).then(|| {
                let sign = if y.mean >= x.mean { '+' } else { '-' };
                (
                    change,
                    format!("{}: {} → {} ({sign}{change} %)", x.name, x.mean, y.mean),
                )
            })
        })
        .collect();
    moves.sort_by(|p, q| q.0.cmp(&p.0).then_with(|| p.1.cmp(&q.1)));
    moves
        .into_iter()
        .take(limit)
        .map(|(_, text)| text)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_sets_parse_and_pull_in_what_they_need() {
        let o = parse_rules("rebellion").unwrap();
        for need in ["state", "unrest", "polity", "council", "rebellion"] {
            assert!(o.has(need), "{need}");
        }
        assert!(!o.has("trade"));
        assert_eq!(parse_rules("all").unwrap(), CampaignOptions::ALL);
        assert_eq!(parse_rules("").unwrap(), CampaignOptions::NONE);
        assert_eq!(parse_rules("game").unwrap(), CampaignOptions::GAME);
        let plain = parse_rules("game,-psyche").unwrap();
        assert!(!plain.psyche && plain.with("psyche", true).unwrap() == CampaignOptions::GAME);
        let o = parse_rules("all,-justice").unwrap();
        assert!(!o.has("justice") && !o.has("rumors") && o.has("state") && o.has("floods"));
        assert!(parse_rules("nope").is_err());
    }

    #[test]
    fn share_codes_round_trip() {
        for spec in ["none", "all", "careers,trade,floods", "all,-diplomacy"] {
            let options = parse_rules(spec).unwrap();
            let code = share_code(0xBEEF, &options);
            assert_eq!(
                parse_share_code(&code).unwrap(),
                (0xBEEF, options),
                "{code}"
            );
        }
        assert!(parse_share_code("NOPE-1-ALL").is_err());
    }

    #[test]
    fn every_layer_requirement_is_an_earlier_layer() {
        for (i, layer) in LAYERS.iter().enumerate() {
            for req in layer.requires {
                assert!(
                    LAYERS[..i].iter().any(|l| l.name == *req),
                    "{} needs {req}",
                    layer.name
                );
            }
        }
    }

    #[test]
    fn summaries_use_integer_means() {
        let mut a = Metrics::default();
        let mut b = Metrics::default();
        a.population = 10;
        b.population = 15;
        let stats = summarize(&[a, b]);
        assert_eq!((stats[0].mean, stats[0].min, stats[0].max), (12, 10, 15));
    }
}
