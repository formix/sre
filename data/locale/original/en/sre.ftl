### Solar Realms Elite for Linux: the "original" text set, English.
### Wording of SRE 0.994b (Amit Patel, 1995), from strings in SRE.EXE.
### Texts marked "new" have no original equivalent (Linux remake only).
### Variables ($credits, $galaxy, ...) are filled by the program; see
### TRANSLATING.md.

## prompts (new)

ui-yes-no = [Y/n]
ui-no-yes = [y/N]
ui-yes = Yes
ui-no = No
ui-range = { "  " }[{ $min } to { $max }, Enter={ $default }]
ui-invalid-amount = Please enter an amount from 0 to { $max } (K = thousand, M = million, > = maximum).
ui-out-of-range = Please enter a number from { $min } to { $max }.
ui-press-key = [Press a key]
list-separator = ,{ " " }
list-pair = { " " }and{ " " }
list-last = , and{ " " }

## choosing a galaxy (new)

choose-none = The game has not been reset.  Please inform the sysop.
choose-title = Galaxies
choose-entry = [{ $key }] { $galaxy }
choose-prompt = Which one?
choose-unknown = There is no galaxy named { $galaxy }.

## galaxy lock (new)

lock-busy = { $player } is playing { $galaxy } since { $since }.
lock-wait = Do you want to wait
lock-waiting = Waiting for the galaxy to be free (Ctrl+C to give up)...

## reset

reset-not-allowed = Only root can reset a galaxy.
reset-bad-name = Please use a name rather than symbols.
reset-title = Reset
reset-galaxy = Galaxy: { $galaxy }
reset-exists = { $galaxy } already exists.  Erase it and start a new game
reset-inflation = Do you want Inflation
reset-days = How many days before maintenance runs
reset-turns = How many turns should be allowed per maintenance interval
reset-protection = How many turns of protection
reset-tax = What is the galactic tax rate [per 1000 credits]
reset-planets = How many planets are initially available
reset-planet-limit = How many planets per turn can be bought (-1 = no limit)
reset-regeneration = How many seconds between new planets
reset-food = How many thousands of megatons of food
reset-done = The game was reset.

## session

session-welcome = Welcome to { $galaxy }!
maintenance-hourly = Running hourly maintenance...
maintenance-daily = Running daily maintenance...
maintenance-erased = Empire { $empire } erased - inactive for { $days } days.
maintenance-collapsed = Player { $empire } has collapsed!
session-resume = Continuing previously interrupted turn...
session-allowance = You receive { $credits } credits from the Galactic Coordinator!
session-no-turns = You have used all of your turns for today.
session-turns-every = (You receive { $turns } turns every { $days } days.)
session-last-turn = This is your last turn today.
session-continue = Continue

## creating an empire

create-title = Creating New Empire
create-full = Sorry - this game is full.
create-prompt = Choose a name for your new empire:
create-none = An empire was not created.
create-symbols = Please use a name rather than symbols.
create-longer = Please use a longer name.
create-used = That name is already being used by empire { $empire }.  Please choose another name.
create-confirm = Name your empire { $empire }
create-done = You now rule { $empire }.

## galaxy menu

menu-galaxy = Galaxy Menu
menu-play = [4] Play SRE!
menu-status = [5] See Your Status
menu-scores = [8] Scores
menu-quit = [Q] Quit
menu-which = Which one?  [Enter=4]

## status screen

status-title = Empire Status
status-score = Score:
status-turns = Turns Left:
status-money = Money:
status-bank-savings = Bank Savings={ $credits }
status-bank-loan = Bank Loan={ $credits }
status-population = Pop:
status-population-value = { $millions } Million   (Tax Rate={ $tax_rate }%)
status-food = Food:
status-food-value = { $megatons } Megatons
status-covert = Covert:
status-covert-value = { $agents } Agents
status-insurgency = Insurgency:
status-command-ship = Cmd. Ship:
status-command-ship-value = { $percent }% completed
status-military = Military:
status-soldier =
    { $count ->
        [one] Soldier
       *[other] Soldiers
    }
status-fighter =
    { $count ->
        [one] Fighter
       *[other] Fighters
    }
status-defense-station =
    { $count ->
        [one] Defense Station
       *[other] Defense Stations
    }
status-general =
    { $count ->
        [one] General
       *[other] Generals
    }
status-heavy-cruiser =
    { $count ->
        [one] Heavy Cruiser
       *[other] Heavy Cruisers
    }
status-light-cruiser =
    { $count ->
        [one] Light Cruiser
       *[other] Light Cruisers
    }
status-carrier =
    { $count ->
        [one] Carrier
       *[other] Carriers
    }
status-effectiveness = Effectiveness
status-net-worth = Net Worth={ $net_worth }
status-planets = Planets:
status-total = Total={ $planets }
status-protection-left =
    { $turns ->
        [one] You have { $turns } turn of protection left.
       *[other] You have { $turns } turns of protection left.
    }
status-last-protection = You are in the LAST turn of protection!
status-year = It is year { $year } after the end of protection.
status-turns-today = You have { $turns } turns left today.
violence-0 = Peaceful
violence-1 = Mild Insurgencies
violence-2 = Occasional Riots
violence-3 = Violent Demonstrations
violence-4 = Political Conflicts
violence-5 = Internal Violence
violence-6 = Revolutionary Warfare
violence-7 = Under Coup
violence-unknown = (unknown)
planet-petroleum = Petroleum
planet-education = Education
planet-tourism = Tourism
planet-food = Food
planet-research = Research
planet-ore = Ore
planet-government = Government
planet-urban = Urban
planet-supply = Supply
planet-anti-pollution = Antipollution

## production

production-food = { $megatons } megatons of food grown.
production-food-polluted = { $megatons } megatons of food were grown, due to excessive pollution.
production-light-cruisers = { $light_cruisers } light cruisers were produced by your research planets.
production-supply = Your supply planets produce { $soldiers } soldiers, { $fighters } fighters, { $defense_stations } defense stations, { $heavy_cruisers } heavy cruisers, { $generals } generals, { $carriers } carriers, and { $credits } credits.
production-ore = { $credits } credits worth of ore has been mined.
production-tourism = { $credits } credits have been earned from tourist attractions.
production-urban = { $credits } credits were collected as trade taxes on urban planets.
production-petroleum = { $credits } credits have been earned from petroleum pumping.
production-pollution-released = { $exatons } exatons of pollutants have been released into the galactic atmosphere.
production-pollution-removed = { $exatons } exatons of pollutants have been removed from the galactic atmosphere.
production-taxes = You collect { $credits } credits in taxes.

## expenses

expenses-total = Your empire requires { $bill } credits this year.  You have { $money } credits.
expenses-automatic = Pay everything automatically
expenses-planets = Maintaining your planets requires { $credits } credits.
expenses-loan = For your loan, the bank requires that you pay back { $credits } credits.
expenses-military = Your military requires { $credits } credits.
expenses-violence = Violence within your empire can be reduced by spending { $credits } credits.
expenses-effectiveness = Your Army's effectiveness can be raised by spending { $credits } credits.
expenses-donation = The Galactic Coordinator asks that you donate { $credits } credits.
expenses-pay = Pay how much?
expenses-visit-bank = Do you wish to visit the bank
expenses-reconsider = Not paying for maintenance of your empire may lead to DISASTEROUS consequences!  Do you wish to reconsider

## food market and feeding

market-welcome = Welcome to the Solar Food Market
market-available = Current quantity available is { $megatons }.  Food is in { $demand } demand.
market-demand-very-low = very low
market-demand-low = low
market-demand-moderate = moderate
market-demand-medium = medium
market-demand-high = high
market-demand-great = great
market-refused = That is not possible.
market-stock = You currently have { $megatons } megatons of food.
market-choice = Would you like to [B]uy, [S]ell, [V]isit the bank, or [C]ontinue?
market-buy = At { $price } credits per megaton, how many megatons of food would you like to buy?  [MAX={ $max }]
market-sell = At { $price } credits per megaton, how many megatons of food would you like to sell?  [MAX={ $max }]
feed-people = Your people require { $megatons } megatons of food.
feed-army = Your Army needs { $megatons } megatons of food.
feed-give = How much will you give?
feed-warning = Failure to feed your people/army will lead to civil war and/or loss of forces.
feed-reconsider = Do you wish to reconsider your actions

## population

population-born = { $millions } million people were born in your empire.
population-died = { $millions } million citizens die.
population-died-pollution = { $millions } million citizens die, including { $pollution_millions } million from galactic pollution.
population-immigrated = { $millions } million people immigrate to your empire.
population-emigrated = { $millions } million citizens emigrate from your empire.
population-net = A net population change of { $millions } million people.
population-love = Your people love thee and hope you rule forever!

## civil war

civil-war-plunge = Without { $cause }, your empire plunges into a { $size } CIVIL WAR!
civil-war-cause-money = money
civil-war-cause-food = food
civil-war-size-inconsequential = inconsequential
civil-war-size-minor = minor
civil-war-size-small = small
civil-war-size-large = large
civil-war-size-major = major
civil-war-size-disastrous = disastrous
civil-war-lose = You lose { $planets } planets (total { $planets_left }) and { $millions } million people.
civil-war-also-lose = You also lose { $units }.
civil-war-aid = The Galactic Coordinator offers to give you some funds to recover from the civil war.  Do you accept
civil-war-aid-received = You receive { $credits } credits.
civil-war-aid-luck = The Galactic Coordinator wishes you luck in rebuilding your empire!
unit-soldier =
    { $count ->
        [one] soldier
       *[other] soldiers
    }
unit-fighter =
    { $count ->
        [one] fighter
       *[other] fighters
    }
unit-defense-station =
    { $count ->
        [one] defense station
       *[other] defense stations
    }
unit-heavy-cruiser =
    { $count ->
        [one] heavy cruiser
       *[other] heavy cruisers
    }
unit-general =
    { $count ->
        [one] general
       *[other] generals
    }
unit-carrier =
    { $count ->
        [one] carrier
       *[other] carriers
    }
unit-light-cruiser =
    { $count ->
        [one] light cruiser
       *[other] light cruisers
    }

## army (unpaid military)

army-troops = { $soldiers } troops desert you.
army-generals = { $generals } generals leave your army.
army-fighters = { $fighters } fighters decay due to lack of maintainance funds.
army-heavy-cruisers = { $heavy_cruisers } heavy cruisers decompose due to lack of funds.
army-light-cruisers = { $light_cruisers } light cruisers fail to work due to lack of proper maintenance.
army-defense-stations = { $defense_stations } defense stations fall into ruins.
army-carriers = { $carriers } carriers are no longer functional.

## scores

scores-title = List of Players/Scores:
scores-header = ID  Empire                               Planets     Score  Net Worth
scores-row = { $planets }     { $score }     { $net_worth }

## Government Spending

spend-title = Government Spending
spend-header = { "    " }Item                   Price    Owned
spend-item-soldiers = Soldiers
spend-item-fighters = Fighters
spend-item-defense-stations = Defense Stations
spend-item-generals = Generals
spend-item-command-ship = Command Ship
spend-item-planets = Colonize Planets
spend-item-agents = Covert Agents
spend-item-heavy-cruisers = Heavy Cruisers
spend-item-carriers = Carriers
spend-sell = Sell
spend-money-turns = You have { $money } credits, and { $turns } turns.
spend-money = You have { $money } credits.
spend-which = Which one?
spend-buy = Buy how many { $item }?  [MAX={ $max }]
spend-cannot-afford = You can not afford any { $item }!
spend-generals-room = One government planet is required for every 50 generals.  You don't have space on your planets for more generals.
spend-agents-room = One government planet is required for every 300 agents.  You don't have space on your planets for more covert agents.
ship-complete = You have already completed work on your command ship!
ship-cannot-afford = You can't afford to start your command ship now.
ship-added = You added some strength to your command ship.
ship-started = You started work on your command ship.  Your workers will automatically add 5% to the strength of the command ship each year.
sell-title = Selling
sell-buy = Buy
sell-how-many = Sell how many { $item }?  [MAX={ $max }]
sell-none = You don't own any { $item }!
release-title = Release Planets
release-no-money = You receive NO money from releasing planets.
planets-title = Buy Planets
planets-none = There are no planets available to be colonized.
planets-available = There are { $planets } planets available.
planets-per-turn = You may buy { $planets } planets per turn.
planets-earnings = Current earnings:  [Ore = { $ore }] [Tourism = { $tourism }] [Petroleum = { $petroleum }].
planets-which = Which type of planet?
planets-how-many = How many planets?  [MAX={ $max }]
unit-agent =
    { $count ->
        [one] covert agent
       *[other] covert agents
    }
unit-command-ship =
    { $count ->
        [one] command ship
       *[other] command ships
    }
unit-planet =
    { $count ->
        [one] planet
       *[other] planets
    }

## the Solar Bank

bank-name = First Intergalactic Bank of The Solar Realm
bank-welcome = Welcome to { $bank }
bank-savings = You have { $money } credits, and { $bank } credits in the bank.
bank-loan = You have { $money } credits, and you have a loan of { $loan } credits.
bank-menu-savings = [W]ithdraw, [I]nvest, [B]onds, [D]eposit, or [Q]uit?
bank-menu-loan = Take a [L]oan, [I]nvest, [B]onds, [D]eposit, or [Q]uit?
bank-deposit =
    At a { $rate }% daily interest rate,
    how much do you wish to deposit?  [MAX={ $max }]
bank-repay-loan = You have loaned { $loan } credits at a { $rate }% annual interest rate.
bank-repay = How much do you wish to pay back?  [MAX={ $max }]
bank-withdraw-capped = [SRE can only handle numbers up to { $limit }, so some money will have to stay in the bank.]
bank-withdraw = How much do you wish to withdraw?  [MAX={ $max }]
bank-overdrawn = Your credit is overdrawn.
bank-environmentalist = This bank rewards environmentalists who have set up anti-pollution planets; you have a better credit rating with us.
bank-borrow =
    At a { $rate }% annual interest rate,
    how much do you wish to borrow?  [MAX={ $max }]
bank-finance-charge = That will require a { $credits } finance charge.
bank-yearly-payment = The yearly payment is { $credits } credits.
bank-loan-sure = Are you sure you want a loan
bank-loan-short = The bank is unable to find the full sum of money for loan.

## investments

investments-title = Investments
investments-list = List investments
investments-make = Make an investment
investments-configure = Configure your bonds
investments-cancel = Kancel bond offers
# (new)
investments-quit = Quit
# (new)
investments-which = Which one?
investments-none = You have no investments.
investments-header = ###  Bonds                                  Credits   Turn  Hours
invest-title = Make an Investment
# (new) An empire's bonds in the purchase menu.
invest-entry = { $bonds } ({ $empire })
bonds-treasury = Galactic Treasury Bonds
treasury-offer = For 8,500 credits, you can buy Galactic Treasury Bonds, which return 10,000 credits after { $turns } turns, or 1 (real) hour, whichever is later.
invest-how-many = How many would you like?  [MAX={ $max }]
invest-notified = You will be notified when your bonds mature.  (Sometime after year { $year }.)
player-offer = These bonds are available for { $price } credits.  They pay { $payout } credits after either { $turns } turns or { $hours } (real) hours, whichever is later.
invest-short = Your financial team could only acquire { $count } bonds at this time.
bonds-not-offering = You are not currently offering any bonds.
bonds-offer-ask = Do you wish to offer bonds
bonds-offering = Your empire currently offers { $bonds } for { $price } credits, which pays { $payout } credits when it matures.
bonds-maturity = The bonds mature after after { $turns } turns and { $hours } (real) hours.
bonds-change-name = Do you wish to change the name
bonds-name-prompt = Enter a name for your bonds: (please make it plural)
# (new) The name offered before the player picks one.
bonds-default-name = { $empire } Bonds
bonds-price = How much should each bond cost?
bonds-payout = How much should be paid when the bond matures?
bonds-maturity-help = You can set the maturity date in terms of game turns, (real) hours, or both.  Set 0 if you do not want one or the other.
bonds-turns = What is the number of turns before maturity?
bonds-hours = What is the minimum number of hours before maturity?
bonds-no-maturity =
    You have specified 0 for both turns and hours.
    You must set either the number of turns or the numbers of hours.
bonds-too-profitable = The Galactic Coordinator does not permit you to create such a bond.  It thinks your bonds are too profitable.  Try lowering your payoff and try again.
bonds-max = How many bonds can be bought (maximum) at a time?
bonds-stop = Do you wish to stop offering bonds
bonds-returned = Your { $bonds } have returned your investment, giving you { $credits } credits in the bank.
bonds-crashed-some = Your { $bonds } have crashed, giving you only { $credits } credits in the bank.
bonds-crashed = Your { $bonds } have crashed!
bonds-reinvested = { $credits } credits have been re-invested because your bank was full.
notice-bond-payoff = { $credits } credits were taken from you to pay for for bond payoffs.
notice-assets-sold = { "  " }Some of your assets had to be sold to get cash for this expense.

## daily maintenance

maintenance-backups = Making backups...
maintenance-lottery-won = { $empire } has won the Super Daily Lottery today!  ({ $credits } credits)
masters-solar = { $empire } has been chosen today's Solar Master, and has received a { $credits } credit bonus!
masters-solar-again = { $empire } has been once again chosen today's Solar Master, and has received a { $credits } credit bonus!
masters-planet = { $empire } has been chosen today's Planet Master!
masters-planet-again = { $empire } is still the Planet Master!
masters-weapons = { $empire } has been chosen the new Weapons Master!
masters-weapons-pacts = { $empire } has been chosen the new Weapons Master, and lost some defense pacts!
interest-boom = Interest rates go up to { $rate }% as the galaxy's economy booms!
interest-raids = Interest rates fall sharply to { $rate }% as pirate raids increase!
interest-weakening = The galaxy's interest rates fall to { $rate }% in response to a weakening economy.
interest-slightly = Bank interest rates fall slightly to { $rate }%.
interest-rise = Bank interest rates rise to { $rate }%.
today-solar-master = Today's Solar Master is { $empire }!
today-planet-master = Today's Planet Master is { $empire }!
today-weapons-master = Today's Weapons Master is { $empire }!
# (new) `sre maint` skips a galaxy in play.
maint-later = Its player's session runs the maintenance; try again later.

## Super Daily Lottery

lottery-you-won = You've won the Super Daily Lottery!!!
lottery-prize-banked = { $credits } credits has been placed in your bank account.
lottery-buy-ask = Would you like to buy Super Daily Lottery Tickets
lottery-have = You currently have { $tickets } tickets.
lottery-jackpot = The jackpot is currently { $credits } credits.
lottery-how-many = At { $price } credits each, how many tickets would you like to buy?  [MAX={ $max }]
lottery-bought = You have bought { $tickets } tickets for tomorrow's lottery.

## treaties

treaty-none = No Relations
treaty-neutrality = Neutrality/Peace Treaty
treaty-free-trade = Free Trade Agreement
treaty-minor-alliance = Minor Alliance Pact
treaty-armed-defense = Armed Defense Pact
treaty-cruiser-protection = Cruiser Protection Plan
treaty-total-defense = Total Defense Pact
treaty-custom = Custom Treaty
treaty-with-percent = { $treaty } ({ $soldiers }%/{ $cruisers }%)

## diplomacy

menu-diplomacy = [9] Diplomacy
diplomacy-title = Diplomacy
diplomacy-view = View Relations
diplomacy-propose = Propose Other Treaty
diplomacy-break = Break Treaty
# (new)
diplomacy-quit = Quit
diplomacy-which = What would you like to do?
# (new) Choosing an empire.
diplomacy-to-whom = Which empire?
# (new)
choose-empire-none = There is no other empire in this galaxy.
# (new) Other empires exist, but none can be chosen (e.g. treaty partners
# for a covert operation).
choose-empire-none-allowed = No other empire can be chosen for that.
# (new)
diplomacy-which-treaty = Which treaty?
diplomacy-you-weapons-master = You cannot get a defense treaty while you are the Weapons Master!
diplomacy-partner-weapons-master = { $empire } is the Weapons Master; you cannot get a defense treaty with today's Weapons Master.
diplomacy-already-proposed = You have already proposed a { $treaty } for { $days } turns to { $empire }!
diplomacy-break-sent = You have sent word that you would like to break a treaty!
diplomacy-already-have = You already have a { $treaty } for { $days } turns with { $empire }!
diplomacy-replace = Replace previous actions
diplomacy-days = How many days?  [MAX={ $max }]
diplomacy-custom-help =
    In a Custom Treaty, you may set the percentage of soldiers and
    heavy cruisers that are sent in the event of your treaty partner
    being attacked.  The total percentage of cruisers and soldiers can be up to 60%.
diplomacy-custom-soldiers = Percentage of soldiers to send:
diplomacy-custom-cruisers = Percentage of cruisers to send:
diplomacy-provides = This treaty will provide { $soldiers }% soldier defense and { $cruisers }% cruiser defense.
diplomacy-proposed = { $treaty }: proposed for { $days } days.
diplomacy-cancel-proposal = You have proposed a { $treaty } to { $empire }.  Do you wish to cancel the proposal
diplomacy-no-relations = You have no relations with { $empire }!
diplomacy-already-broken = You have already sent word that you wish to break the treaty!
diplomacy-break-word = You send word that you wish to break the treaty.
relations-title = Relations with other empires
relations-entry = { $empire }: { $treaty } for { $days } days.
relations-proposed-to-you = Proposed
relations-rejected = Rejected
relations-accepted = Accepted
relations-broken = Treaty Broken
# (new) A proposal you sent, not answered yet.
relations-proposed = (your proposal waits)
# (new)
relations-none = You have no relations with other empires.
treaty-accepted-by = { $empire } accepts the { $treaty }.
# The original names the treaty proposed; the remake no longer knows it.
treaty-rejected-by = { $empire } rejects the treaty proposal.
treaty-broken-by = { $empire } has dishonorably broken a treaty with you!
treaty-proposal = { $empire } proposes a { $treaty } for { $days } days.
treaty-involves = It involves { $soldiers }% soldier defense and { $cruisers }% cruiser defense.
treaty-accept = Do you accept
treaty-accepted = Treaty Accepted
treaty-rejected = Treaty Rejected
treaty-made-neutrality = Because you are the Weapons Master, the treaty has been changed to Neutrality.

## trading

unit-credit =
    { $count ->
        [one] credit
       *[other] credits
    }
unit-food =
    { $count ->
        [one] megaton of food
       *[other] megatons of food
    }
trade-item-soldiers = Soldiers
trade-item-fighters = Fighters
trade-item-generals = Generals
trade-item-money = Money
trade-item-food = Food
trade-item-agents = Agents
trade-item-cruisers = Cruisers
trade-item-carriers = Carriers
# (new)
trade-nothing = nothing
# (new)
trade-to-whom = To which empire?
trade-your-offer = Your Offer
trade-your-demands = Your Demands
trade-offer-header = { "    " }Item                    Sending         Owned
trade-demand-header = { "    " }Item                     Demand
# (new) Enter ends the table.
trade-which-item = Which item?  [Enter=done]
trade-new-send = New amount of { $item } to send?  [MAX={ $max }]
trade-new-demand = New amount of { $item } to demand?  [MAX={ $max }]
trade-fleet-requires = Current fleet requires { $carriers } carriers.
trade-more-carriers = This is { $carriers } more carriers than you have.
trade-not-enough-carriers = You don't have enough carriers to send the fleet.
trade-send = Send this trade deal
trade-sent = Trading fleet sent.
trade-received = { $empire } has sent a trading deal:
trade-terms = In return for { $offer }, you must send back { $demand }.
trade-in-protection = However, since you are in protection, you cannot trade with other empires.
trade-cannot-pay = However, you can not meet the demands right now.
trade-keep-or-reject = Do you wish to [K]eep for later or [R]eject?
trade-no-relations = However, you no longer have any relations with that empire.
trade-accept = Accept this deal?  [Y]es, [N]o, or [I]gnore for now:
trade-accepted-by = { $empire } accepted your trade agreement.
trade-rejected-by = { $empire } rejected your trade agreement.
trade-returned = A trading fleet was not able to continue, and has returned.

## attacks

attack-title = Attack Options
attack-conventional = Conventional Invasion
attack-guerilla = Guerilla Ambush
attack-pirate-raid = Pirate Raid
attack-pirate-spy = Spy on Pirates
attack-nuclear = Nuclear Offensive
attack-chemical = Chemical Warfare
attack-psionic = Psionic Attack
# (new)
attack-quit = Quit
# (new)
attack-which = Which one?
attack-whom = Attack Empire:
attack-no-nuclear = You have no nuclear weapons!
attack-no-chemical = You have no chemical weapons!
attack-no-psionic = You have no psionic bomb!
# The pirate teams' names are two words (resource Pirate<n>.Name).
pirate-first-0 = Arcadian
pirate-first-1 = Galactic
pirate-first-2 = Extraterrestrial
pirate-first-3 = Intergalactic
pirate-first-4 = Infinite
pirate-first-5 = SRE
pirate-first-6 = Solar
pirate-first-7 = Space
pirate-first-8 = Storm
pirate-first-9 = Xandorian
pirate-first-10 = Freedom
pirate-first-11 = Planetary
pirate-first-12 = Doomed
pirate-first-13 = Compiler
pirate-first-14 = Nemesis
pirate-first-15 = Uncertain
pirate-first-16 = Empire
pirate-first-17 = Gooey
pirate-first-18 = Runtime
pirate-second-0 = Gangs
pirate-second-1 = Invaders
pirate-second-2 = Looters
pirate-second-3 = Marauders
pirate-second-4 = Raiders
pirate-second-5 = Twins
pirate-second-6 = Thieves
pirate-second-7 = Thugs
pirate-second-8 = Babies
pirate-second-9 = Pirates
pirate-second-10 = Dieters
pirate-second-11 = Bugs
pirate-second-12 = Blobs
pirate-second-13 = Nimwits
pirate-second-14 = Warhogs
pirate-second-15 = Sharks
pirate-second-16 = Rogues
pirate-name = { $first } { $second }
raid-no-teams = No pirate teams have been created.
raid-teams-title = Pirate Teams
# (new)
raid-which = Which team?
raid-fleet = Specify your attack fleet:
raid-credits = Credits
raid-soldiers = Soldiers
raid-fighters = Fighters
raid-cruisers = Cruisers
raid-ask = { $item }:{ " " }
raid-ask-max = { $item }:  [MAX={ $max }]
raid-won = You lost { $units }, and you { $how } the { $pirate }.
raid-slaughtered = slaughtered
raid-crushed = crushed
raid-humiliated = humiliated
raid-defeated = defeated
raid-captured = You captured { $plunder }.
raid-failed = You lost { $units }; you were unable to defeat the { $pirate }.
pirate-spy-title = Spy Report on Pirate Teams
pirate-spy-header = Team                                Planets  Net Worth
pirate-spy-row = { $planets }  { $net_worth }
attack-protected = You can not attack { $empire } because that empire is under protection!
attack-have-treaty = You have a { $treaty } with { $empire }.
attack-neutrality = Your Neutrality Treaty prevents you from attacking.
attack-allied = You cannot attack your allies unless you first break the treaty from the Diplomacy Menu.
attack-collapsed = That empire has collapsed!
attack-continue = Do you wish to continue
attack-need-defense = You do not have enough defense to be out of protection yet.
attack-need-soldiers = You do not have enough soldiers to be out of protection yet.
attack-too-small = Your empire is too small to be out of protection yet.
attack-void-protection = Are you sure you would like to void your protection by attacking
attack-short-both = { "  " }You do not have enough generals and carriers to lead all your forces into battle.
attack-short-generals = { "  " }You do not have enough generals to lead all your forces into battle.
attack-short-carriers = { "  " }You do not have enough carriers to lead all your forces into battle.
attack-take-soldiers = Take how many soldiers?  [MAX={ $max }]
attack-take-fighters = Take how many fighters?  [MAX={ $max }]
attack-take-light-cruisers = Take how many light cruisers?  [MAX={ $max }]
attack-take-heavy-cruisers = Take how many heavy cruisers?  [MAX={ $max }]
attack-aborted = ABORTED
attack-drafted = { $soldiers } soldiers are drafted.
attack-allies-send = { $empire }'s allies send { $soldiers } soldiers and { $cruisers } heavy cruisers.
attack-won = You have won the battle!
attack-captured = You capture { $planets } planets and { $credits } credits.
attack-wiped-out = { $empire } is completely destroyed!!!
attack-lost = You have lost the battle.
attack-you-lost = You lost { $units }.
attack-they-lost = { $empire } lost { $units }.
invaded-demolished = { $empire } demolished your empire and spread terror throughout the land!
invaded-devastation = { $empire } invaded your empire and caused devastation!
invaded-damage = { $empire } caused considerable damage to your land in a fierce attack.
invaded-defeated = { $empire } attacked you and defeated your forces.
invaded-repelled = { $empire } attacked but was repelled by your forces.
invaded-unable = { $empire } attempted an invasion but was unable to penetrate your defenses.
invaded-feeble = { $empire } made a feeble attempt to invade your lands.
# (new) What the invader took, and the defender's losses.
invaded-taken = You lost { $planets } planets and { $credits } credits.
invaded-losses = Your forces lost { $units }.
ally-defended = You defended { $ally } against { $empire } and lost { $units }.
guerilla-you-have = You have { $soldiers } soldiers.
guerilla-send = How many soldiers to send?  [MAX={ $max }]
guerilla-withdraw = Withdraw after loss of how many soldiers?  [MAX={ $max }]
guerilla-battle = A battle to the death...
guerilla-success = You have weakened the enemy without revealing your identity.
guerilla-riots = Riots break out in your opponent's empire due to your ambush.
guerilla-discovered = Your immoral acts have been discovered and reported to { $empire }.
guerilla-you-lost = You lost { $soldiers } soldiers.
ambushed-secret = Someone attempted a secret guerilla invasion of your empire!  You lost { $soldiers } soldiers defending.
ambushed-by = { $empire } attempted a guerilla invasion of your empire!  You lost { $soldiers } soldiers defending.
nuclear-warning =
    The Galactic Coordinator has outlawed nuclear weapons due to the environmental destruction they cause.  By using the bomb, you will be seriously angering It.
    Are you sure you wish to do this
nuclear-booby-trapped = Your bomb was booby-trapped, and you completely destroyed { $planets } of your own planets with the Nuclear Bomb!
nuclear-destroyed = You completely destroyed { $planets } planets with the Nuclear Bomb!
nuked-by = You lost { $planets } planets in a Nuclear Attack from { $empire }.
chemical-warning = The Galactic Coordinator has outlawed chemical weapons.  By using the barrel of chemicals, you will be seriously angering It.  Are you sure you wish to do this
chemical-sabotaged = Your opponent sent { $agents } agents to sabotage your weapon.  You kill { $millions } million of your own civilians!
chemical-killed = You kill { $millions } million innocent civilians.
gassed-by = { $millions } million civilians were killed by chemical attacks by { $empire }.
gassed-sabotaged = { $empire } attempted to use chemical weapons on you; your covert intelligence discovered their plot and sabotaged their weapon!
psionic-sure = Are you sure you wish to attack with the psionic weapon
psionic-done = You brought { $empire } down to UNDER COUP.
psionic-by = A psionic weapon from { $empire } devastated your population.

## covert operations

covert-title = Covert Operations
covert-spy = Send spy
covert-insurgent-aid = Insurgent aid
covert-set-up = Set up
covert-dissension = Support dissension
covert-demoralize = Demoralize troops
covert-bombing = Bombing operations
covert-infiltration = Infiltration
covert-hostages = Take hostages
covert-bribe = Bribe spy
# (new)
covert-quit = Quit
covert-you-have =
    You have { $money } credits and { $agents ->
        [one] { $agents } covert agent
       *[other] { $agents } covert agents
    }.
    What would you like to do?
# (new)
covert-which = Which one?
# (new)
covert-whom = Which empire?
covert-set-up-attacker = Choose an 'attacker' empire:
covert-set-up-defender = Choose a 'defender' empire:
covert-no-sense = That makes no sense.
covert-cannot-afford = You cannot afford that.
# (new)
covert-no-agents = You have no covert agents.
# (adapted) The original says "per day" for set-ups, bombings and
# hostages, whose record is cleared every turn.
covert-already = But you have already performed that covert op on that empire!  Limit one empire per turn.
# (adapted) The original says "Limit one empire per turn." for these
# operations too, but never clears their record: once per empire, ever.
covert-already-once = But you have already performed that covert op on that empire!  Only once per empire.
covert-chance = Chance of success:  { $chance }.
covert-continue = Do you want to continue
chance-nonexistent = NONEXISTENT
chance-very-slim = VERY SLIM
chance-slim = SLIM
chance-unfavorable = UNFAVORABLE
chance-fair = FAIR
chance-favorable = FAVORABLE
chance-good = GOOD
chance-fairly-good = FAIRLY GOOD
chance-almost-certain = ALMOST CERTAIN
covert-executed = Your covert agent was caught and was publicly executed!
covert-spy-success =
    Your spy was successful.
    Spy results are...
covert-already-top = That empire already is { $state }.
covert-insurgency-raised = Your spy was successful in raising { $empire }'s insurgency to { $state }.
covert-bombed-all = You successfully destroyed all of the enemy's food supplies.
covert-bombed-some = You destroyed some of the enemy's food supplies.
covert-blew-up = Your covert agent accidentally blew themself up.
covert-electrocuted = Your covert agent was unsuccessful, and was electrocuted.
infiltration-title = Infiltration Ops
infiltration-intercept = Intercept Messages
# (sic)
covert-spy-planted = Your spy was has been planted.
infiltration-status = Diplomatic Status
covert-sent-set-up = You have sent an agent to set up { $framed } and { $empire }.
covert-sent-dissension = You have sent a covert agent to { $empire } to support dissension.
covert-sent-demoralize = You have sent a covert agent to { $empire } to demoralize troops.
covert-sent-hostages = You have sent a covert agent to { $empire } to take hostages.
caught-spying = A covert agent from { $empire } was caught spying on your empire and was terminated!
caught-insurgents = A covert agent from { $empire } was caught trying to aid insurgents and was executed!
caught-bombing = A covert agent from { $empire } was caught trying to destroy your food supplies and was executed!
caught-relations = A covert agent from { $empire } was caught trying to discover relations of your empire and was killed!
caught-intercept = A covert agent from { $empire } was caught trying to intercept your messages and was killed!
covert-bribe-already = You already have a spy working for you in that empire!
covert-bribe-no-agents = That empire has no agents to bribe!
covert-bribed = You have successfully bribed an agent from { $empire }.
covert-agent-executed = Your covert agent was executed!
caught-bribe = A covert agent from { $empire } was caught trying to bribe your covert agent and was shot!
double-title = ALERT!  Double Agents
double-alert = Your Intelligence Agency has determined that at least one covert agent is actually a double-spy, spying for another empire.
double-money = You have { $credits } credits.
double-find = Find a double-spy
double-eliminate = Eliminate all spies
double-bribe = Bribe a double spy
double-ignore = Ignore this threat
double-entry = { $label }  { $credits }
double-cannot-afford = You can not afford to do that!
double-sure = Are you sure
double-found = You found an agent from { $empire }.
double-found-total =
    { $count ->
        [one] You found a total of { $count } double-spy.
       *[other] You found a total of { $count } double-spies.
    }
double-killed =
    { $count ->
        [one] You killed { $count } double-spy.
       *[other] You killed { $count } double-spies.
    }
double-hired = You hired an agent from { $empire }.
caught-dissension = A covert agent from { $empire } was caught trying to support dissension and was executed!
caught-demoralize = A covert agent from { $empire } was caught trying to demoralize troops and was executed!
caught-hostages = A covert agent from { $empire } was caught trying to take hostages and was executed!
caught-set-up = A covert agent from { $empire } was caught trying to make you think { $framed } attacked you.
bombed-food = A bomb blew up food supplies!
mission-dissension = { $soldiers } soldiers dissented from your army due to propaganda.
mission-demoralized = Mysterious shipments of alcohol demoralized your troops.
mission-ransom = Terrorists took hostages and you had to pay { $credits } credits as ransom.
mission-set-up = { $empire } attacked you.
result-dissension = You successfully supported dissension of { $soldiers } soldiers of the army of { $empire }.
result-dissension-failed = You failed to cause dissension in { $empire }.
result-demoralize = You succeeded in demoralizing troops of { $empire }.
result-demoralize-failed = You failed to demoralize troops in { $empire }.
result-hostages = Your covert agent succeeded in taking { $credits } credits from { $empire } as ransom for hostages.
result-hostages-failed = You failed to take hostages in { $empire }.
result-set-up = Your covert agent was successful in setting up { $framed } and { $empire }.
result-set-up-failed = Your covert agent was caught setting up { $empire }, and was executed.

## random events (turn step 9)

research-0 = New mining techniques increase ore production!
research-1 = Developments in mining technology increase ore production!
research-2 = New mining equipment increases ore production!
research-3 = A new mine increases ore production!
research-4 = An advertising miracle increases tourism profits!
research-5 = Your developers use mass advertising to boost tourism!
research-6 = Your marketing droids offer special discounts to bring new tourists to your planets!
research-7 = Your marketing experts offer two-for-one deals to encourage tourists to visit your empire!
research-8 = Your advertising managers use mass e-mail to advertise tourist spots!
research-9 = A new tourist attraction increases the popularity of your tourism planets!
research-10 = A new tourist attraction is a total flop!
research-11 = A new tourist attraction increases the popularity of your tourism planets!
research-12 = A new tourist attraction increases the popularity of your tourism planets!
research-13 = Your universities have hired new professors!
research-14 = Your university has hired Dr. Brains!
research-15 = Your university has hired Dr. Disector!
research-16 = Your university has hired Dr. Doom!
research-17 = Your university has hired Dr. Crusher!
research-18 = Your university has hired Mr. Rogers!
research-19 = Your university has hired Bill Gates!
research-20 = New pesticides prevent food loss to insects!
research-21 = Artificial growth chemicals increase food production!
research-22 = New agricultural machines increase food output!
research-23 = Advances in agriculture increase crop production!
research-24 = A new fort increases the output of supply planets!
research-25 = New training facilities increase military production!
research-26 = New substances are discovered that aid in fighting pollution!
research-27 = A kind solar wind helps your antipollution planets reduce galactic dust!
research-28 = A new tourist attraction increases the popularity of your tourism planets!
research-29 = A new tourist attraction increases the popularity of your tourism planets!
research-30 = A new tourist attraction increases the popularity of your tourism planets!
research-31 = New mass-transportation devices boost urban trade!
research-32 = New roads boost urban trade!
research-33 = New subways boost urban trade!
research-34 = New transporters boost urban trade!
research-35 = New maglev trains boost urban trade!
research-36 = New hovercraft boost urban trade!
research-37 = New peoplemovers boost urban trade!
research-38 = New highways boost urban trade!
research-39 = New monorails boost urban trade!
research-40 = New levitators boost urban trade!
event-mothership = Your research planets develop a Mothership carrier capable of carrying 100,000 fighters into battle.
event-agents-killed = { $agents } covert agents are killed in covert civil wars caused by spy overpopulation.
event-generals-killed = { $generals } generals kill each other in military conflicts caused by overpopulation of generals.
event-leader-0 = Amit Patel
event-leader-1 = Emperor Reko
event-leader-2 = Bill Clinton
event-leader-3 = Gengher Kahn
event-leader-4 = King Jello
event-leader-5 = a Talking Horse
event-leader-6 = Ziggy the Dinosaur
# (adapted) The original names its sysop here; the remake has none.
event-leader-sysop = the Sysop
event-revolt = { $planets } planets revolt under the leadership of { $leader }.
event-credits-stolen = { $credits } credits were stolen by { $pirate }!
event-cruisers-stolen = { $cruisers } cruisers were stolen by { $pirate }.
event-aunt-edna = { $cruisers } cruisers were given to you by Aunt Edna!
event-tax-riots = { $millions } million people were killed in riots due to high tax rates!
event-violence = Violence increases in your empire!
event-food-eaten-0 = { $megatons } megatons of food were eaten by velociraptors!
event-food-eaten-1 = Crop disease destroyed { $megatons } megatons of food!
event-food-eaten-2 = Arcadian locusts destroy { $megatons } megatons of food!
event-food-eaten-3 = Amit Patel swallowed { $megatons } megatons of food in one gulp!
# (adapted) "Your hungry Sysop, <name>, ate ..." without the name.
event-food-eaten-4 = Your hungry Sysop ate { $megatons } megatons of food!
event-food-stolen = { $megatons } megatons of food were stolen by { $pirate }!
event-harsh-weather = { $megatons } megatons of food were destroyed due to harsh weather.
event-birthday-0 = potatoes and onions
event-birthday-1 = carrots and peas
event-birthday-2 = leafy vegetables
event-birthday-3 = candy bars
event-birthday-4 = cheese
event-birthday = You received { $megatons } megatons of { $food } for your birthday.
event-pumping-accident = { $exatons } exatons of toxic fumes were released due to a pumping accident.
event-advisor-burped = { $exatons } exatons of toxic fumes were released when one of your advisors burped.
event-deserters = { $soldiers } soldiers desert your training camps.
event-recruits = { $soldiers } soldiers joined your army.
event-general-captured = 1 general was captured by { $pirate }.
event-general-hanged = 1 general lost a game of Solar Hangman, and was hanged.
event-general-bungee = 1 general was lost bungee-jumping off the cliffs of Raekel IV.
event-agents-captured = { $agents } covert agents were captured by { $pirate }.
event-soldiers-forced = { $soldiers } soldiers have been forced to join the { $pirate } force.
event-disaster =
    { $planets ->
        [one] { $planets } planet was { $how }!
       *[other] { $planets } planets were { $how }!
    }
event-disaster-0 = devastated by a tear in the fabric of space-time
event-disaster-1 = destroyed in a Supernova Explosion
event-disaster-2 = swallowed by a hungry sysop
event-disaster-3 = lost in a Nebular Collapse
event-disaster-4 = lost in a BBS Crash
event-disaster-5 = sucked into a black hole
event-disaster-6 = destroyed in inter-planetary warfare
event-disaster-7 = eaten by a One-Eyed Purple Planet Eater
event-disaster-8 = towed away by a Federation Starship
event-disaster-captured = captured by { $pirate }
trader-0 = a sleazy trader
trader-1 = Bauk'ar de Gorash,
trader-2 = Torras Ysarr,
trader-3 = a well dressed trader
trader-4 = Diku Mudd
trader-nuclear = You are approached by { $trader } who offers you a Nuclear Bomb!
trader-nuclear-buy = Buy a nuclear bomb for 3,000,000 credits
trader-nuclear-bought = You have bought one nuclear bomb from the underground trading market.
trader-nuclear-short = But you can't afford it right now.
trader-chemicals = A well-dressed trader approaches you and offers to sell a megaton of Chemicals for chemical warfare.
trader-chemicals-buy = Buy a barrel of chemicals for 1,000,000 credits
trader-chemicals-bought = You have bought one barrel of chemicals from the underground trading market.
trader-chemicals-short = But you can't afford it.
trader-psionic = A well-known smuggler approaches you and offers to sell a one-pound Psionic Bomb to you.
trader-psionic-buy = Buy a psionic bomb for { $credits } credits
trader-psionic-bought = You have bought a psionic bomb from the smuggler.
trader-psionic-short = You tell him that you cannot afford it.
trader-withdraw = Withdraw funds from the bank for this purchase

## messages (turn steps 18..20, Galaxy Menu 6 and 7)

menu-read-messages = [6] Read Messages
menu-send-messages = [7] Send Messages
# (new) Galaxy Menu 6 with no message.
msg-none = You have no messages.
msg-from = From:    { $empire }
msg-to = To:      { $empires }
msg-flags = Flags:   { $flags }
msg-flag-anonymous = (anonymous)
msg-flag-public = (public)
msg-anonymous-name = <Anonymous>
msg-public-to = (Public Message)
msg-all = All
msg-spy = { "    " }(reported by a spy)
# (adapted) The original's default key, K (Keep), is shown.
msg-ask = [R]eply, [Q]uoted reply, or [D]elete?  [Enter=Keep]
msg-public-ask = [D]elete or [K]eep?
msg-reply-public = Publicly post your reply
msg-reply-copy = Send a copy to all original recipients
msg-reply-author = Include the original (anonymous) author
# (new) A reply with no one to go to.
msg-no-one = There is no one to send the reply to.
msg-destinations = Destinations: { $empires }
msg-choose = Choose Empires [* for a public message] >
msg-lines = You have { $lines } lines for the message.  /S to save!
msg-commands = Command:  /S=save  /A=abort  /L=list  /C=clear
msg-sure = Are you sure?
msg-aborting = Aborting...
msg-list = List:
msg-cleared = Cleared message; start over.
msg-ask-anonymous = Anonymous
msg-ask-days = How many days would you like to leave this public message up?
# (new)
msg-sent = Message sent.
turn-end-ask = Do you wish to { $choices }, or [N]one?
turn-end-attack = [A]ttack
turn-end-trade = [T]rade
turn-end-message = send a [M]essage
turn-end-only-attack = Do you wish to send an attack
turn-end-only-trade = Do you wish to trade
turn-end-only-message = Do you wish to send a message

## news (Galaxy Menu 2 and 3)

menu-new-news = [2] New News
menu-daily-news = [3] Daily News
news-new-since = New news since { $date }:
news-which-day = See news from how many days ago?  [0=Today, or 1-9]
news-days =
    { $days ->
        [one] { $days } day
       *[other] { $days } days
    }
news-missing = The news file from { $days } days ago is missing.
news-bullet = { " " }·{ "  " }
news-star-title = { "   " }The Galactic Star                                         { $date }
news-star-rule = ___________________________________________________________________________
news-bob-title = { "   " }Farmer Bob's Guide to the Galaxy        Printed Annually
news-bob-rule = ───────────────────────────────────────────────────────────────────────────
news-rahad-title = { "   " }Centurion Rahad's Galactic Times        { $date }
news-rahad-rule = ═══════════════════════════════════════════════════════════════════════════
news-crops-0 = It looks like a good year for crops.
news-crops-1 = The space storm passing through this part of the galaxy may lead to crop failures!
news-crops-2 = Eat your broccoli!
news-farm-0 = This year will be great for Arcadian sheep farmers.
news-farm-2 = Overpopulation of Regalian Redfoxes may lead to lower fur prices.
news-farm-3 = No news is good gnus.
news-tollway = Galactic tollway { $number }'s construction may disrupt Unkulian onyx grazing planets.
news-rahad-returns = Centurion Rahad has come out of retirement to take over this news agency.
news-military-0 = The Yip have been improving their weapon systems, much to the dismay of the Galactic Coordinator.
news-military-2 = Military hardware prices may go up as skirmishes in the inner Antarean sector heat up.
news-science-station = Science Station { $station } is being converted into a military outpost.
news-military-target = { $empire } appears to be a good military target.
news-strong-opponent = { $empire } would be a strong opponent.
news-united-offense = Computer psychohistory models predict that { $empire } can be defeated by a united offense.
news-all-quiet = All is quiet, unfortunately.
news-rahad-retiring = Centurion Rahad is considering retiring!
news-reko-0 = The Galactic Coordinator steals Reko's car!
news-reko-1 = Covert agents kidnap Reko's daughter!
news-reko-2 = Rumors spread that Emperor Reko has picked Abraham Lincoln as heir to his throne!
news-perot = Ross Perot denounces the use of free trade agreements.
news-galaxy-0 = A band of pirates terrorizes the galaxy, news at 11.
news-galaxy-1 = Bank managers complain as the number of loans has taken a sharp turn downwards.
news-galaxy-2 = Lottery officials were found 'fixing' the numbers!
news-galaxy-3 = Rumors are that investments are a good buy.
# (sic) "bankrupcy"
news-star-bankrupt = The Galactic Star is on the verge of bankrupcy.  Can another newspaper take over?
news-pulverized = { $attacker } pulverized { $victim }.
news-devastated = { $attacker } devastated { $victim }.
news-demolished = { $attacker } demolished { $victim }.
news-invaded = { $attacker } invaded { $victim }.
news-defeated = { $attacker } defeated { $victim }.
news-completely-destroyed = { $attacker } completely destroyed { $victim }.
news-unsuccessfully-attacked = { $attacker } unsuccessfully attacked { $victim }.
news-ambush = { $attacker } attempted a guerilla invasion of { $victim }.
news-own-nuke = { $empire } was hit by { $empire }'s own nuclear bomb!
news-nuked = { $victim } was hit by a nuclear bomb traced to { $attacker }.
news-own-gas = The ruler of { $empire } killed { $millions } million of { $empire }'s own civilians with a chemical weapon!
news-gassed = { $attacker } used chemical weapons to kill innocent civilians in { $victim }.
news-psionic = { $victim } was hit by a psionic bomb from { $attacker }.
news-raided = { $empire } raided { $pirate }.
news-raid-failed = { $empire } attempted to raid { $pirate }, but failed.
news-caught-insurgents = { $by } attempted to aid insurgents in { $target }!
news-caught-dissension = { $by } was caught trying to support dissension in { $target }.
news-caught-demoralize = { $by } was caught trying to demoralize troops of { $target }.
news-caught-hostages = { $by } was caught trying to take hostages from { $target }.
news-caught-set-up = { $by } attempted to set up { $framed } and { $target }.
news-civil-war = { $empire } has suffered a major civil war!
news-game-reset = The game was reset.
