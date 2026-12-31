//! Unit tests of the credit rules, on a settled island with the stage held fixed.
use super::super::*;
use super::stages::stage_for;
use super::{rules, CreditTotals, Lender, Loan, Purpose};

const DAYS_PER_YEAR: u32 = 336;

pub(super) fn settled() -> (World, Campaign) {
    let options = CampaignOptions {
        credit: true,
        temper: false,
        // The tests that need a vault put one in: with the rule on, it would already lend.
        mint: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
    for _ in 0..DAYS_PER_YEAR {
        world.advance_day();
    }
    let mut campaign = world.campaign.take().expect("daily campaign");
    campaign.lending.loans.clear();
    campaign.lending.debt.iter_mut().for_each(|debt| *debt = 0);
    campaign.lending.barred.clear();
    campaign.lending.totals = CreditTotals::default();
    campaign.lending.defaults = [0; MAX_TOWNS];
    campaign.lending.fit(campaign.homes.len());
    for town in 0..MAX_TOWNS {
        campaign.lending.residents[town] = world.towns[town].population;
    }
    pin(&mut campaign, "contract");
    (world, campaign)
}

/// Holds every town at one way of lending.
pub(super) fn pin(campaign: &mut Campaign, id: &str) {
    let stage = rules().stages.iter().position(|s| s.id == id).unwrap();
    campaign.lending.stage = [stage; MAX_TOWNS];
    campaign.lending.staged = true;
    campaign.lending.pinned = true;
    campaign.lending.ranked = None;
}

/// Two households of town 0 with members: (poor, rich).
pub(super) fn pair(campaign: &Campaign) -> (usize, usize) {
    let mut homes =
        campaign.active_homes.iter().copied().filter(|&home| {
            campaign.homes[home].town == 0 && campaign.homes[home].members.len() > 1
        });
    (homes.next().unwrap(), homes.next().unwrap())
}

/// Makes `home` hungry, penniless and with wages, in a town whose treasury gives no alms.
pub(super) fn needy(campaign: &mut Campaign, home: usize) {
    campaign.homes[home].coins = 0;
    campaign.treasury[0] = 0;
    campaign.lending.earned_last[home] = 100_000;
    for &id in &campaign.homes[home].members.clone() {
        campaign.lives[id].hunger = 30;
    }
    campaign.rations.resize(campaign.lives.len(), 8);
}

fn lend(campaign: &mut Campaign, borrower: usize, lender: Lender, owed: u64, term: u32) {
    let event = campaign.event_add(EventKind::Credit, Some(0), &[], None, String::new());
    campaign.lending.loans.push(Loan {
        borrower,
        lender,
        purpose: Purpose::Bread,
        principal: owed,
        owed,
        opened: campaign.day,
        due: campaign.day + term,
        defaulted: None,
        forborne: false,
        event,
        vault: 0,
    });
    campaign.lending.debt[borrower] += owed;
}

#[test]
fn a_hungry_household_with_wages_borrows_some_days_of_bread_from_the_rich() {
    let (_world, mut campaign) = settled();
    let (poor, wealthy) = pair(&campaign);
    needy(&mut campaign, poor);
    campaign.homes[wealthy].coins = 5_000_000;
    campaign.lending.ranked = None;
    // With nobody who lends for a living in town, the richest household is asked.
    let guild = careers::track_by_id(&rules().guild_track).unwrap() as u8;
    campaign.jobs.retain(|_, job| job.track != guild);
    let total = campaign.total_coins();
    let day_cost = campaign.bread_cost(poor);
    campaign.borrow_for_bread(poor);
    let loan = *campaign.loans().last().expect("a loan");
    assert_eq!(loan.borrower, poor);
    assert_eq!(loan.principal, day_cost * rules().loan_days);
    assert_eq!(campaign.homes[poor].coins, loan.principal);
    // Bread bears interest only where the data says so; a house or a cargo always does.
    assert_eq!(loan.owed > loan.principal, rules().bread_interest);
    assert_eq!(campaign.household_debt(poor), loan.owed);
    let Lender::Home(rich) = loan.lender else {
        panic!("the treasury lent with rich neighbours at hand")
    };
    assert_eq!(campaign.household_claims(rich), loan.owed);
    assert_eq!(rich, wealthy, "not the richest");
    assert_eq!(campaign.total_coins(), total);
    // With bread paid for a month it does not borrow again.
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.loans().len(), 1);
}

#[test]
fn nobody_borrows_without_hunger_without_wages_or_while_the_town_gives_alms() {
    let (_world, mut campaign) = settled();
    let (poor, _) = pair(&campaign);
    needy(&mut campaign, poor);
    for &id in &campaign.homes[poor].members.clone() {
        campaign.lives[id].hunger = 0;
    }
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty(), "borrowed without hunger");
    needy(&mut campaign, poor);
    campaign.lending.earned_last[poor] = 0;
    campaign.lending.earned[poor] = 0;
    campaign.borrow_for_bread(poor);
    assert!(
        campaign.loans().is_empty(),
        "borrowed with nothing to pledge"
    );
    needy(&mut campaign, poor);
    campaign.treasury[0] = 1_000_000;
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty(), "borrowed what alms would give");
    needy(&mut campaign, poor);
    campaign.lending.barred.insert(poor, campaign.day + 1);
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty(), "a defaulter got credit");
}

#[test]
fn the_treasury_lends_when_no_neighbour_can_and_the_vault_when_it_cannot() {
    let (world, mut campaign) = settled();
    let (poor, _) = pair(&campaign);
    needy(&mut campaign, poor);
    for &home in &campaign.active_homes.clone() {
        if home != poor && campaign.homes[home].town == 0 {
            let coins = std::mem::take(&mut campaign.homes[home].coins);
            campaign.markets[0].firm += coins;
        }
    }
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty(), "lent out of nothing");
    campaign.mint_on = true;
    campaign.mint_vault = 1_000_000;
    let total = campaign.total_coins();
    campaign.borrow_for_bread(poor);
    let loan = campaign.loans()[0];
    assert_eq!(loan.lender, Lender::Treasury(0));
    assert_eq!(campaign.mint_vault, 1_000_000 - loan.principal);
    assert_eq!(campaign.total_coins(), total);
    // Repaid: the principal goes back to the vault and the interest to the treasury.
    campaign.homes[poor].coins = 10_000_000;
    campaign.markets[0].firm -= 10_000_000 - loan.principal;
    campaign.monthly_credit(&mut { world });
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.mint_vault, 1_000_000);
    assert_eq!(campaign.treasury[0], loan.owed - loan.principal);
    assert_eq!(campaign.total_coins(), total);
}

#[test]
fn a_debtor_pays_from_its_wages_and_each_month_what_it_holds_above_its_bread() {
    let (mut world, mut campaign) = settled();
    let (poor, rich) = pair(&campaign);
    let keep = campaign.bread_cost(poor) * rules().repay_keep_days;
    campaign.homes[poor].coins = keep + 40;
    let before = campaign.homes[rich].coins;
    lend(&mut campaign, poor, Lender::Home(rich), 11_000, 400);
    // Each day the lender takes its share of the wages before they are spent.
    campaign.lending.today[poor] = 5_000;
    campaign.homes[poor].coins += 5_000;
    campaign.markets[0].firm -= 5_000;
    campaign.withhold_wages();
    let share = 5_000 * campaign.stage(0).installment_permille / 1_000;
    assert!(share > 0);
    assert_eq!(campaign.homes[poor].coins, keep + 40 + 5_000 - share);
    assert_eq!(campaign.household_debt(poor), 11_000 - share);
    campaign.withhold_wages();
    assert_eq!(
        campaign.household_debt(poor),
        11_000 - share,
        "wages taken twice"
    );
    campaign.homes[poor].coins -= 5_000 - share;
    campaign.markets[0].firm += 5_000 - share;
    let owed = 11_000 - share;
    // At the month's end, what it holds above its bread.
    campaign.monthly_credit(&mut world);
    assert_eq!(campaign.homes[poor].coins, keep);
    assert_eq!(campaign.homes[rich].coins, before + share + 40);
    assert_eq!(campaign.household_debt(poor), owed - 40);
    assert_eq!(campaign.credit_books(), (owed - 40, owed - 40));
    campaign.homes[poor].coins += 15_000;
    campaign.homes[rich].coins -= 15_000;
    campaign.monthly_credit(&mut world);
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.homes[rich].coins, before + 11_000 - 15_000);
    assert_eq!(campaign.credit_totals().defaults, 0);
}

#[test]
fn a_default_takes_only_what_exceeds_the_protected_bread_then_wages_then_gives_up() {
    let (mut world, mut campaign) = settled();
    let (poor, rich) = pair(&campaign);
    let rule = rules();
    let stage = campaign.stage(0);
    let protect = campaign.bread_cost(poor) * rule.protect_days;
    campaign.homes[poor].coins = protect + 25;
    let total = campaign.total_coins();
    lend(&mut campaign, poor, Lender::Home(rich), 1_000_000, 0);
    campaign.monthly_credit(&mut world);
    assert_eq!(campaign.homes[poor].coins, protect, "bread was not spared");
    let loan = campaign.loans()[0];
    assert_eq!(loan.owed, 1_000_000 - 25);
    assert!(loan.defaulted.is_some());
    assert_eq!(campaign.credit_totals().defaults, 1);
    assert_eq!(campaign.town_credit(0).in_default, 1);
    assert_eq!(campaign.credit_pressure(0) > 0, rule.unrest_weight > 0);
    let told = campaign.events.last().unwrap();
    assert_eq!(told.kind, EventKind::Default);
    assert_eq!(told.cause, Some(loan.event));
    // The debtor's name suffers and the lender remembers.
    let (debtor, creditor) = (campaign.head(poor).unwrap(), campaign.head(rich).unwrap());
    assert!(campaign.standing(debtor)[1] < 0);
    assert!(campaign.lives[creditor]
        .opinions
        .iter()
        .any(|&(peer, opinion)| peer == debtor && opinion < 0));
    // No new credit while it lasts.
    needy(&mut campaign, poor);
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.loans().len(), 1);
    // A larger share of each day's wages than a debtor in good standing gives up.
    campaign.homes[poor].coins = 100_000;
    campaign.lending.today[poor] = 40_000;
    campaign.withhold_wages();
    assert_eq!(
        campaign.homes[poor].coins,
        100_000 - 40_000 * rule.garnish_permille / 1_000
    );
    // And nothing out of wages that only cover the day's bread.
    campaign.lending.today[poor] = campaign.bread_cost(poor);
    campaign.withhold_wages();
    assert_eq!(
        campaign.homes[poor].coins,
        100_000 - 40_000 * rule.garnish_permille / 1_000
    );
    assert!(rule.garnish_permille > stage.installment_permille);
    // When the garnishment ends the rest is given up.
    campaign.day = loan.defaulted.unwrap();
    campaign.monthly_credit(&mut world);
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.household_debt(poor), 0);
    assert!(campaign.credit_totals().written_off > 0);
    assert_eq!(campaign.credit_books(), (0, 0));
    let _ = total;
}

#[test]
fn debts_are_paid_before_heirs_and_claims_pass_to_them() {
    let (_world, mut campaign) = settled();
    let (poor, rich) = pair(&campaign);
    campaign.homes[poor].coins = 70;
    let before = campaign.homes[rich].coins;
    lend(&mut campaign, poor, Lender::Home(rich), 100, 400);
    campaign.credit_estate(poor);
    assert_eq!(campaign.homes[poor].coins, 0);
    assert_eq!(campaign.homes[rich].coins, before + 70);
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.credit_totals().written_off, 30);
    assert_eq!(campaign.credit_books(), (0, 0));
    // The lender's household dies out: its heirs hold the claim, or the treasury does.
    let heir = campaign
        .active_homes
        .iter()
        .copied()
        .find(|&home| home != poor && home != rich)
        .unwrap();
    lend(&mut campaign, poor, Lender::Home(rich), 100, 400);
    lend(&mut campaign, heir, Lender::Home(rich), 50, 400);
    campaign.credit_heirs(rich, 0, Some(heir));
    assert_eq!(campaign.household_claims(heir), 100);
    assert_eq!(campaign.household_debt(heir), 0, "the heir owed itself");
    campaign.credit_heirs(heir, 0, None);
    assert_eq!(campaign.loans()[0].lender, Lender::Treasury(0));
    assert_eq!(campaign.credit_books(), (100, 100));
}

#[test]
fn a_household_that_joins_another_takes_its_debts_and_claims_along() {
    let (_world, mut campaign) = settled();
    let (poor, rich) = pair(&campaign);
    let third = campaign
        .active_homes
        .iter()
        .copied()
        .find(|&home| home != poor && home != rich)
        .unwrap();
    lend(&mut campaign, poor, Lender::Home(rich), 100, 400);
    lend(&mut campaign, third, Lender::Home(poor), 40, 400);
    campaign.credit_moved(poor, third);
    assert_eq!(campaign.household_debt(poor), 0);
    assert_eq!(
        campaign.household_debt(third),
        100,
        "its own claim on itself is void"
    );
    assert_eq!(campaign.household_claims(rich), 100);
    assert_eq!(campaign.credit_books(), (100, 100));
}

#[test]
fn a_riot_burns_what_the_poor_owe() {
    let (_world, mut campaign) = settled();
    let (poor, rich) = pair(&campaign);
    lend(&mut campaign, poor, Lender::Home(rich), 100, 400);
    lend(&mut campaign, rich, Lender::Treasury(0), 60, 400);
    let riot = campaign.event_add(EventKind::Unrest, Some(0), &[], None, String::new());
    campaign.credit_riot(0, &[poor], riot);
    assert_eq!(campaign.household_debt(poor), 0);
    assert_eq!(
        campaign.household_debt(rich),
        60,
        "the rich keep their debts"
    );
    assert_eq!(campaign.credit_totals().forgiven, 100);
    assert_eq!(campaign.events.last().unwrap().cause, Some(riot));
    assert_eq!(campaign.credit_books(), (60, 60));
}

#[test]
fn a_town_lends_the_way_its_knowledge_allows() {
    let id = |held: Option<&[&str]>| rules().stages[stage_for(held)].id.as_str();
    assert_eq!(id(Some(&[])), "favor");
    assert_eq!(id(Some(&["letters.tally"])), "tally");
    assert_eq!(id(Some(&["trade.weights", "letters.writing"])), "tally");
    let law = [
        "trade.weights",
        "letters.writing",
        "letters.written_law",
        "trade.bookkeeping",
    ];
    assert_eq!(id(Some(&law)), "contract");
    assert_eq!(id(Some(&law[..3])), "tally", "law without the books");
    let bank: Vec<&str> = law.iter().copied().chain(["trade.banking"]).collect();
    assert_eq!(id(Some(&bank)), "bank");
    assert_eq!(id(None), rules().without_discoveries);
}

#[test]
fn a_founding_town_lends_by_word_and_learns_to_write_debts_down() {
    let (mut world, mut campaign) = settled();
    campaign.lending.pinned = false;
    campaign.refresh_stages(Some(&mut world));
    for town in 0..campaign.town_count {
        let held = campaign.techniques(town);
        assert_eq!(campaign.lending.stage[town], stage_for(Some(&held)));
    }
    assert!(
        (0..campaign.town_count).any(|town| campaign.credit_stage(town).0 == "favor"),
        "a year in, some town still lends by word"
    );
}

#[test]
fn a_favour_bears_no_interest_and_cannot_be_collected() {
    let (mut world, mut campaign) = settled();
    pin(&mut campaign, "favor");
    let (poor, wealthy) = pair(&campaign);
    needy(&mut campaign, poor);
    campaign.homes[wealthy].coins = 5_000_000;
    campaign.borrow_for_bread(poor);
    let loan = campaign.loans()[0];
    assert_eq!(loan.owed, loan.principal, "a favour with interest");
    let stage = campaign.stage(0);
    let limit = 100_000 * stage.limit_wage_permille / 1_000;
    assert!(loan.principal <= limit);
    // It comes due unpaid: nothing is taken, the favour is lost and remembered.
    let coins = campaign.homes[poor].coins.min(10);
    campaign.homes[poor].coins = coins;
    campaign.day = loan.due;
    campaign.monthly_credit(&mut world);
    assert_eq!(campaign.homes[poor].coins, coins, "a favour was seized");
    assert!(campaign.loans().is_empty());
    let totals = campaign.credit_totals();
    assert_eq!((totals.defaults, totals.seized), (1, 0));
    assert_eq!(totals.written_off, loan.owed);
    assert_eq!(campaign.town_credit(0).in_default, 0);
    assert!(campaign.standing(campaign.head(poor).unwrap())[1] < 0);
    needy(&mut campaign, poor);
    campaign.borrow_for_bread(poor);
    assert!(campaign.loans().is_empty(), "trusted again at once");
}

#[test]
fn kin_are_asked_first_where_a_debt_is_a_favour() {
    let (_world, mut campaign) = settled();
    pin(&mut campaign, "favor");
    let (poor, _) = pair(&campaign);
    needy(&mut campaign, poor);
    let house = campaign.lives[campaign.head(poor).unwrap()].house;
    let kin = campaign.active_homes.iter().copied().find(|&home| {
        home != poor
            && campaign.homes[home].town == 0
            && campaign
                .head(home)
                .is_some_and(|id| campaign.lives[id].house == house)
    });
    let Some(kin) = kin else {
        return; // this island's first household has no kin in town
    };
    let stranger = campaign
        .active_homes
        .iter()
        .copied()
        .find(|&home| home != poor && home != kin && campaign.homes[home].town == 0)
        .unwrap();
    campaign.homes[stranger].coins = 5_000_000;
    campaign.homes[kin].coins = 1_000_000;
    campaign.lending.ranked = None;
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.loans()[0].lender, Lender::Home(kin));
}

#[test]
fn a_tallied_debt_is_seized_at_its_term_and_the_rest_is_lost() {
    let (mut world, mut campaign) = settled();
    pin(&mut campaign, "tally");
    let (poor, rich) = pair(&campaign);
    let protect = campaign.bread_cost(poor) * rules().protect_days;
    campaign.homes[poor].coins = protect + 25;
    lend(&mut campaign, poor, Lender::Home(rich), 1_000_000, 0);
    campaign.monthly_credit(&mut world);
    assert_eq!(campaign.homes[poor].coins, protect);
    assert!(
        campaign.loans().is_empty(),
        "wages pledged before written law"
    );
    let totals = campaign.credit_totals();
    assert_eq!((totals.defaults, totals.seized), (1, 25));
    assert_eq!(totals.written_off, 1_000_000 - 25);
}

#[test]
fn a_bank_shares_each_loan_among_several_lenders_at_a_lower_rate() {
    let (_world, mut campaign) = settled();
    let (poor, _) = pair(&campaign);
    needy(&mut campaign, poor);
    campaign.borrow_for_bread(poor);
    let signed = campaign.loans()[0];
    campaign.credit_riot(0, &[poor], signed.event);
    pin(&mut campaign, "bank");
    needy(&mut campaign, poor);
    campaign.borrow_for_bread(poor);
    let loans = campaign.loans().to_vec();
    assert!(loans.len() > 1, "one lender bore it all");
    assert!(loans.len() <= campaign.stage(0).pool);
    let mut lenders: Vec<String> = loans.iter().map(|l| format!("{:?}", l.lender)).collect();
    lenders.sort();
    lenders.dedup();
    assert_eq!(lenders.len(), loans.len());
    assert_eq!(
        loans.iter().map(|loan| loan.principal).sum::<u64>(),
        campaign.homes[poor].coins
    );
    let rate =
        |loan: &Loan, months: u64| (loan.owed - loan.principal) * 1_000 / loan.principal / months;
    if rules().bread_interest {
        assert!(rate(&loans[0], 24) < rate(&signed, 12));
    } else {
        assert_eq!(rate(&loans[0], 24), 0, "bread on credit bore interest");
    }
    assert_eq!(campaign.credit_books().0, campaign.household_debt(poor));
}

#[test]
fn a_house_is_bought_on_credit_only_where_debts_are_signed() {
    let (_world, mut campaign) = settled();
    campaign.building_on = true;
    let (poor, _) = pair(&campaign);
    for &home in &campaign.active_homes.clone() {
        if campaign.homes[home].town == 0 {
            campaign.housed.insert(home);
        }
    }
    campaign.housed.remove(&poor);
    campaign.homes[poor].coins = 0;
    campaign.lending.earned_last[poor] = 100_000;
    pin(&mut campaign, "tally");
    let total = campaign.total_coins();
    assert!(!campaign.pay_for_house(0, false), "a house on a tally");
    assert!(campaign.loans().is_empty());
    pin(&mut campaign, "contract");
    assert!(campaign.pay_for_house(0, false));
    assert!(campaign.housed(poor));
    let loan = campaign.loans()[0];
    assert_eq!((loan.borrower, loan.purpose), (poor, Purpose::House));
    assert_eq!(
        loan.due - loan.opened,
        rules().house.term_months * DAYS_PER_MONTH
    );
    assert_eq!(
        campaign.homes[poor].coins, 0,
        "the loan was not spent on the house"
    );
    assert_eq!(campaign.credit_totals().house_loans, 1);
    assert_eq!(campaign.total_coins(), total);
}

#[test]
fn a_merchant_buys_part_of_a_cargo_on_credit_and_pays_from_the_sale() {
    let (_world, mut campaign) = settled();
    let (merchant, wealthy) = pair(&campaign);
    campaign.homes[merchant].coins = 2_000;
    campaign.homes[wealthy].coins = 5_000_000;
    pin(&mut campaign, "favor");
    campaign.rank_lenders();
    assert_eq!(
        campaign.cargo_credit(merchant, 2_000),
        0,
        "a cargo on a favour"
    );
    pin(&mut campaign, "tally");
    campaign.rank_lenders();
    let credit = campaign.cargo_credit(merchant, 2_000);
    assert_eq!(credit, 2_000 * rules().cargo.leverage_permille / 1_000);
    let total = campaign.total_coins();
    assert!(campaign.borrow_for_cargo(merchant, credit));
    let loan = campaign.loans()[0];
    assert_eq!((loan.purpose, loan.principal), (Purpose::Cargo, credit));
    assert!(loan.owed > credit, "a sea loan without interest");
    assert_eq!(campaign.homes[merchant].coins, 2_000 + credit);
    // Already in debt for a cargo, the merchant gets less for the next.
    assert!(campaign.cargo_credit(merchant, 2_000) < credit);
    // A poor sale pays part; a good one clears it. Bread loans wait their turn.
    campaign.repay_cargo(merchant, 500);
    assert_eq!(campaign.household_debt(merchant), loan.owed - 500);
    campaign.repay_cargo(merchant, 1_000_000);
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.homes[merchant].coins, 2_000 + credit - loan.owed);
    assert_eq!(campaign.credit_totals().cargo_loans, 1);
    assert_eq!(campaign.total_coins(), total);
}

#[test]
fn where_debts_are_tallied_the_trade_guild_lends_before_richer_neighbours() {
    let (_world, mut campaign) = settled();
    let (poor, _) = pair(&campaign);
    needy(&mut campaign, poor);
    let others: Vec<usize> = campaign
        .active_homes
        .iter()
        .copied()
        .filter(|&home| home != poor && campaign.homes[home].town == 0)
        .collect();
    let (trader, richer) = (others[0], others[1]);
    let track = careers::track_by_id(&rules().guild_track).unwrap() as u8;
    for &home in &others {
        if let Some(head) = campaign.head(home) {
            campaign.jobs.remove(&head);
        }
    }
    let head = campaign.head(trader).unwrap();
    campaign.jobs.insert(
        head,
        Job {
            track,
            rank: 3,
            skill: 0,
            since: 0,
        },
    );
    assert!(campaign.moneylender(trader) && !campaign.moneylender(richer));
    campaign.homes[trader].coins = 1_000_000;
    campaign.homes[richer].coins = 5_000_000;
    // No kin to ask first in this test: the borrower's lineage is its own.
    let lineage = campaign.lives.len() + 7;
    for &id in &campaign.homes[poor].members.clone() {
        campaign.lives[id].house = lineage;
    }
    pin(&mut campaign, "tally");
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.loans()[0].lender, Lender::Home(trader));
    assert_eq!(campaign.guild_claims().0, campaign.guild_claims().1);
    // By word, the richest neighbour with coin to spare is as good as anyone.
    let event = campaign.loans()[0].event;
    campaign.credit_riot(0, &[poor], event);
    pin(&mut campaign, "favor");
    needy(&mut campaign, poor);
    campaign.borrow_for_bread(poor);
    assert_eq!(campaign.loans()[0].lender, Lender::Home(richer));
}

/// Opens town 0's bank with `coins` deposited by `saver`.
fn banked(campaign: &mut Campaign, saver: usize, coins: u64) {
    pin(campaign, "bank");
    campaign.homes[saver].coins -= coins;
    campaign.lending.bank_vault[0] += coins;
    campaign.lending.deposits.insert(saver, (0, coins));
}

#[test]
fn a_bank_lends_its_deposits_above_the_reserve_and_pays_its_savers() {
    let (mut world, mut campaign) = settled();
    let (poor, saver) = pair(&campaign);
    needy(&mut campaign, poor);
    campaign.homes[saver].coins = 2_000_000;
    let total = campaign.total_coins();
    banked(&mut campaign, saver, 1_000_000);
    assert_eq!(campaign.total_coins(), total, "the chest is not counted");
    let reserve = 1_000_000 * rules().bank.reserve_permille / 1_000;
    assert_eq!(campaign.bank_free(0), 1_000_000 - reserve);
    campaign.borrow_for_bread(poor);
    let loan = campaign.loans()[0];
    assert_eq!(loan.lender, Lender::Bank(0));
    assert_eq!(campaign.bank(0).vault, 1_000_000 - loan.principal);
    assert_eq!(campaign.bank(0).loans, loan.owed);
    // The town now counts more money than there is coin: the deposit and the coin lent.
    assert_eq!(
        campaign.money_supply(),
        campaign.circulating_coins() + loan.principal
    );
    // Repaid with interest, the bank is worth more than it owes and credits its savers.
    campaign.homes[poor].coins += 1_000_000;
    campaign.markets[0].firm -= 1_000_000;
    campaign.monthly_credit(&mut world);
    assert!(campaign.loans().is_empty());
    // Savers are credited only what the bank earned: nothing on bread lent without interest.
    let earned = rules().bread_interest;
    assert_eq!(campaign.household_deposit(saver) > 1_000_000, earned);
    assert_eq!(campaign.credit_totals().deposit_interest > 0, earned);
    assert_eq!(campaign.credit_totals().bank_runs, 0);
    assert_eq!(campaign.total_coins(), total);
}

#[test]
fn a_saver_short_of_bread_draws_on_the_bank_before_borrowing() {
    let (_world, mut campaign) = settled();
    let (saver, _) = pair(&campaign);
    campaign.homes[saver].coins = 500_000;
    banked(&mut campaign, saver, 500_000);
    needy(&mut campaign, saver);
    campaign.borrow_for_bread(saver);
    assert!(
        campaign.loans().is_empty(),
        "borrowed with savings in the bank"
    );
    let drawn = campaign.bread_cost(saver) * rules().loan_days;
    assert_eq!(campaign.homes[saver].coins, drawn);
    assert_eq!(campaign.household_deposit(saver), 500_000 - drawn);
    assert_eq!(campaign.credit_totals().withdrawn, drawn);
}

#[test]
fn a_bank_that_cannot_pay_a_withdrawal_suffers_a_run() {
    let (mut world, mut campaign) = settled();
    let (first, second) = pair(&campaign);
    campaign.homes[first].coins = 300_000;
    campaign.homes[second].coins = 100_000;
    // `needy` empties the treasury further down: empty it before counting the island's coin.
    campaign.treasury[0] = 0;
    let total = campaign.total_coins();
    banked(&mut campaign, first, 300_000);
    campaign.homes[second].coins -= 100_000;
    campaign.lending.bank_vault[0] += 100_000;
    campaign.lending.deposits.insert(second, (0, 100_000));
    // Most of the chest is out on a loan that will not come back in time.
    let debtor = campaign
        .active_homes
        .iter()
        .copied()
        .find(|&home| home != first && home != second && campaign.homes[home].town == 0)
        .unwrap();
    campaign.lending.bank_vault[0] -= 399_990;
    campaign.homes[debtor].coins += 399_990;
    lend(&mut campaign, debtor, Lender::Bank(0), 399_990, 400);
    let spent = std::mem::take(&mut campaign.homes[debtor].coins);
    campaign.markets[0].firm += spent;
    let unrest = campaign.unrest[0];
    // A saver in need asks for more than the 10 coins left.
    needy(&mut campaign, first);
    campaign.borrow_for_bread(first);
    assert!(campaign.lending.bank_short[0]);
    campaign.lending.barred.clear();
    campaign.psyche_turn_on();
    campaign.monthly_credit(&mut world);
    let bank = campaign.bank(0);
    assert_eq!(
        (bank.runs, bank.open, bank.deposits, bank.vault),
        (1, false, 0, 0)
    );
    let totals = campaign.credit_totals();
    assert_eq!(totals.bank_runs, 1);
    assert!(totals.deposits_lost > 390_000, "{totals:?}");
    assert!(campaign.unrest[0] > unrest);
    // The loan is still owed, now to the treasury; no coin was made or lost.
    assert!(campaign
        .loans()
        .iter()
        .any(|loan| loan.borrower == debtor && loan.lender == Lender::Treasury(0)));
    assert!(campaign
        .loans()
        .iter()
        .all(|loan| loan.lender != Lender::Bank(0)));
    let told = campaign.events.last().unwrap();
    assert_eq!(told.kind, EventKind::BankRun);
    let mut savers = [first, second].map(|home| campaign.head(home).unwrap());
    savers.sort_unstable();
    let mut told_of = campaign.psyche_unnamed(told.id).to_vec();
    told_of.sort_unstable();
    assert_eq!(told_of, savers);
    assert_eq!(campaign.total_coins(), total);
    // Shut, it takes no deposits and lends nothing.
    campaign.monthly_credit(&mut world);
    assert_eq!(campaign.bank(0).deposits, 0);
}

#[test]
fn a_deposit_goes_with_the_heirs() {
    let (_world, mut campaign) = settled();
    let (saver, heir) = pair(&campaign);
    campaign.homes[saver].coins = 50_000;
    banked(&mut campaign, saver, 50_000);
    campaign.credit_heirs(saver, 0, Some(heir));
    assert_eq!(campaign.household_deposit(saver), 0);
    assert_eq!(campaign.household_deposit(heir), 50_000);
    campaign.credit_moved(heir, saver);
    assert_eq!(campaign.household_deposit(saver), 50_000);
}

#[test]
fn savings_in_the_bank_still_count_as_the_household_s_wealth() {
    let (world, mut campaign) = settled();
    let (saver, _) = pair(&campaign);
    campaign.homes[saver].coins = 800_000;
    let before = crate::wealth::wealth_of(&world, &campaign);
    banked(&mut campaign, saver, 500_000);
    let after = crate::wealth::wealth_of(&world, &campaign);
    assert_eq!(
        after, before,
        "a deposit made the household poorer on paper"
    );
}

#[test]
fn the_levy_and_the_crowd_reach_savings_in_the_bank() {
    let (_world, mut campaign) = settled();
    assert!(rules().bank.deposits_seen);
    let (saver, _) = pair(&campaign);
    campaign.homes[saver].coins = 500_000;
    let purse_only = campaign.means(saver);
    banked(&mut campaign, saver, 400_000);
    assert_eq!(
        campaign.means(saver),
        purse_only,
        "the bank hid the savings"
    );
    // A charge larger than the purse draws on the deposit, and no coin is lost on the way.
    let total = campaign.total_coins();
    let taken = campaign.charge(saver, 250_000);
    campaign.treasury[0] += taken;
    assert_eq!(taken, 250_000);
    assert_eq!(campaign.homes[saver].coins, 0);
    assert_eq!(campaign.household_deposit(saver), 250_000);
    assert_eq!(campaign.total_coins(), total);
    // A chest that cannot pay hands over what it has, and the bank is marked for a run.
    campaign.lending.bank_vault[0] -= 249_000;
    campaign.markets[0].firm += 249_000;
    let taken = campaign.charge(saver, 100_000);
    campaign.treasury[0] += taken;
    assert_eq!(taken, 1_000);
    assert!(campaign.lending.bank_short[0]);
    assert_eq!(campaign.total_coins(), total);
}

#[test]
fn a_hidden_levy_found_out_is_fined_from_savings_too() {
    let (_world, mut campaign) = settled();
    let (saver, _) = pair(&campaign);
    campaign.homes[saver].coins = 100_000;
    let levy = moments::Levy {
        home: saver,
        town: 0,
        due: 1_000,
        street: false,
        day: campaign.day,
        noticed: true,
    };
    let fine = campaign.evasion_fine(&levy);
    assert!(fine > 0);
    banked(&mut campaign, saver, 100_000);
    assert_eq!(
        campaign.evasion_fine(&levy),
        fine,
        "the bank hid it from the fine"
    );
}

#[test]
fn a_loan_shared_by_five_fails_once() {
    let (mut world, mut campaign) = settled();
    pin(&mut campaign, "bank");
    let (poor, _) = pair(&campaign);
    campaign.homes[poor].coins = 0;
    let lenders: Vec<usize> = campaign
        .active_homes
        .iter()
        .copied()
        .filter(|&home| home != poor && campaign.homes[home].town == 0)
        .take(5)
        .collect();
    for &lender in &lenders {
        lend(&mut campaign, poor, Lender::Home(lender), 1_000, 0);
    }
    let debtor = campaign.head(poor).unwrap();
    let standing = campaign.standing(debtor)[1];
    let told = |campaign: &Campaign| {
        let defaults = campaign.events.iter();
        defaults.filter(|e| e.kind == EventKind::Default).count()
    };
    let before = told(&campaign);
    campaign.monthly_credit(&mut world);
    assert_eq!(campaign.credit_totals().defaults, 1);
    assert_eq!(told(&campaign), before + 1);
    let shame = i32::from(standing) - i32::from(campaign.stage(0).standing_default);
    assert_eq!(i32::from(campaign.standing(debtor)[1]), shame.max(-100));
    // Every lender remembers, and the chronicle names them all.
    let event = campaign
        .events
        .iter()
        .rev()
        .find(|e| e.kind == EventKind::Default);
    let event = event.unwrap();
    assert_eq!(event.actors.len(), 6);
    assert!(event.text.contains("otros 4 acreedores"), "{}", event.text);
}
