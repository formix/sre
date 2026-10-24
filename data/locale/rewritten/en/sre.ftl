### Solar Realms Elite for Linux: the "rewritten" text set, English.
### Our own wording, free of the original's text (docs/DESIGN.md, "Text").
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

choose-none = No galaxy exists yet.  Ask an administrator to run 'sre reset'.
choose-title = Galaxies
choose-entry = [{ $key }] { $galaxy }
choose-prompt = Which one?
choose-unknown = There is no galaxy named { $galaxy }.

## galaxy lock (new)

lock-busy = { $player } is playing { $galaxy } since { $since }.
lock-wait = Do you want to wait
lock-waiting = Waiting for the galaxy to be free (Ctrl+C to give up)...

## reset

reset-not-allowed = Only root may create or wipe a galaxy.
reset-bad-name = A galaxy name needs letters or digits.
reset-title = Reset
reset-galaxy = Galaxy: { $galaxy }
reset-exists = { $galaxy } exists already.  Wipe it and create a new galaxy
reset-inflation = Should prices rise over time (inflation)
reset-days = Days between two maintenance runs
reset-turns = Turns each empire gets per maintenance interval
reset-protection = Protected turns for a new empire
reset-tax = Coordinator tax, in credits per 1000 earned
reset-planets = Planets for sale at the start
reset-planet-limit = Most planets one empire may buy per turn (-1 = any number)
reset-regeneration = Seconds for a new planet to appear on the market
reset-food = Food on the market at the start, in thousands of megatons
reset-done = The galaxy is ready.

## session

session-welcome = You enter the galaxy { $galaxy }.
maintenance-hourly = Hourly upkeep of the galaxy...
maintenance-daily = Daily upkeep of the galaxy...
maintenance-erased = { $empire } vanished from the galaxy after { $days } days without a ruler.
maintenance-collapsed = { $empire } has fallen apart!
session-resume = Picking up the turn you left unfinished...
session-allowance = The Galactic Coordinator grants you { $credits } credits.
session-no-turns = You have no turns left for today.
session-turns-every = (Every { $days } days bring { $turns } new turns.)
session-last-turn = This is the last turn you can play today.
session-continue = Play another turn

## creating an empire

create-title = A New Empire
create-full = No room is left in this galaxy.
create-prompt = Name of your empire:
create-none = No empire was founded.
create-symbols = The name needs some letters.
create-longer = That name is too short.
create-used = { $empire } already carries that name.  Pick another one.
create-confirm = Found the empire { $empire }
create-done = { $empire } is yours to rule.

## galaxy menu

menu-galaxy = Galaxy
menu-play = [4] Play a turn
menu-status = [5] Your empire
menu-scores = [8] Rankings
menu-quit = [Q] Leave
menu-which = Choice  [Enter=4]

## status screen

status-title = State of the Empire
status-score = Score:
status-turns = Turns left:
status-money = Money:
status-bank-savings = Bank Savings={ $credits }
status-bank-loan = Bank Loan={ $credits }
status-population = People:
status-population-value = { $millions } million   (taxes { $tax_rate }%)
status-food = Food:
status-food-value = { $megatons } megatons
status-covert = Spies:
status-covert-value = { $agents } agents
status-insurgency = Unrest:
status-command-ship = Flagship:
status-command-ship-value = { $percent }% built
status-military = Forces:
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
status-net-worth = worth { $net_worth }
status-planets = Planets:
status-total = { $planets } in all
status-protection-left =
    { $turns ->
        [one] You have { $turns } turn of protection left.
       *[other] You have { $turns } turns of protection left.
    }
status-last-protection = This is your final protected turn!
status-year = Your empire has been on its own for { $year } turns.
status-turns-today = { $turns } turns remain today.
violence-0 = Calm
violence-1 = Some unrest
violence-2 = Riots now and then
violence-3 = Angry crowds
violence-4 = Political strife
violence-5 = Open violence
violence-6 = Revolution
violence-7 = Military coup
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
planet-anti-pollution = Cleaner

## production

production-food = Your farms grew { $megatons } megatons of food.
production-food-polluted = Pollution held the harvest down to { $megatons } megatons of food.
production-light-cruisers = Research planets built { $light_cruisers } light cruisers.
production-supply = Supply planets built { $soldiers } soldiers, { $fighters } fighters, { $defense_stations } defense stations, { $heavy_cruisers } heavy cruisers, { $generals } generals and { $carriers } carriers, and earned { $credits } credits.
production-ore = Mining earned { $credits } credits.
production-tourism = Tourists spent { $credits } credits.
production-urban = Urban planets paid { $credits } credits of trade taxes.
production-petroleum = Petroleum sales earned { $credits } credits.
production-pollution-released = Pollution rose by { $exatons } exatons.
production-pollution-removed = Pollution fell by { $exatons } exatons.
production-taxes = Taxes brought in { $credits } credits.

## expenses

expenses-total = This year's bill is { $bill } credits; your treasury holds { $money }.
expenses-automatic = Pay the whole bill
expenses-planets = Planet upkeep: { $credits } credits.
expenses-loan = Loan repayment due: { $credits } credits.
expenses-military = Military upkeep: { $credits } credits.
expenses-violence = Calming the unrest would cost { $credits } credits.
expenses-effectiveness = Training the army back up would cost { $credits } credits.
expenses-donation = The Galactic Coordinator expects { $credits } credits.
expenses-pay = Amount:
expenses-visit-bank = Visit the bank first
expenses-reconsider = Bills left unpaid can tear your empire apart.  Change your payments

## food market and feeding

market-welcome = The Food Market
market-available = { $megatons } megatons are for sale; demand is { $demand }.
market-demand-very-low = very low
market-demand-low = low
market-demand-moderate = moderate
market-demand-medium = medium
market-demand-high = high
market-demand-great = great
market-refused = That trade cannot be made.
market-stock = Your stores hold { $megatons } megatons.
market-choice = [B]uy, [S]ell, [V]isit the bank or [C]ontinue?
market-buy = Price { $price } credits a megaton.  Buy how many?  [MAX={ $max }]
market-sell = Price { $price } credits a megaton.  Sell how many?  [MAX={ $max }]
feed-people = Your people need { $megatons } megatons of food.
feed-army = Your army needs { $megatons } megatons of food.
feed-give = Give:
feed-warning = Hungry people revolt and a hungry army weakens.
feed-reconsider = Change the rations

## population

population-born = { $millions } million births.
population-died = { $millions } million deaths.
population-died-pollution = { $millions } million deaths, { $pollution_millions } million of them from pollution.
population-immigrated = { $millions } million people moved in.
population-emigrated = { $millions } million people left.
population-net = Population change: { $millions } million.
population-love = Your people adore you!

## civil war

civil-war-plunge = Short of { $cause }, your empire falls into a { $size } civil war!
civil-war-cause-money = money
civil-war-cause-food = food
civil-war-size-inconsequential = brief
civil-war-size-minor = minor
civil-war-size-small = small
civil-war-size-large = large
civil-war-size-major = major
civil-war-size-disastrous = ruinous
civil-war-lose = Rebels take { $planets } planets ({ $planets_left } in all) and { $millions } million people die.
civil-war-also-lose = The fighting also costs you { $units }.
civil-war-aid = The Galactic Coordinator offers money to rebuild.  Accept
civil-war-aid-received = { $credits } credits received.
civil-war-aid-luck = The Coordinator wishes you a swift recovery.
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

army-troops = { $soldiers } unpaid soldiers walk away.
army-generals = { $generals } generals resign.
army-fighters = { $fighters } fighters are grounded for lack of upkeep.
army-heavy-cruisers = { $heavy_cruisers } heavy cruisers fall apart for lack of upkeep.
army-light-cruisers = { $light_cruisers } light cruisers break down for lack of upkeep.
army-defense-stations = { $defense_stations } defense stations are abandoned.
army-carriers = { $carriers } carriers stop working.

## scores

scores-title = Rankings
scores-header = ID  Empire                               Planets     Score  Net Worth
scores-row = { $planets }     { $score }     { $net_worth }

## Government Spending

spend-title = Spending
spend-header = { "    " }Item                   Cost     Held
spend-item-soldiers = Soldiers
spend-item-fighters = Fighters
spend-item-defense-stations = Defense Stations
spend-item-generals = Generals
spend-item-command-ship = Flagship
spend-item-planets = New Planets
spend-item-agents = Spies
spend-item-heavy-cruisers = Heavy Cruisers
spend-item-carriers = Carriers
spend-sell = Sell
spend-money-turns = Treasury: { $money } credits; { $turns } turns left today.
spend-money = Treasury: { $money } credits.
spend-which = Choice
spend-buy = How many { $item }?  [MAX={ $max }]
spend-cannot-afford = You cannot pay for any { $item }.
spend-generals-room = Each government planet houses 50 generals; there is no room for more.
spend-agents-room = Each government planet houses 300 spies; there is no room for more.
ship-complete = Your flagship is already finished.
ship-cannot-afford = You cannot pay to start the flagship yet.
ship-added = Work on your flagship advances.
ship-started = Work on your flagship begins; it will grow by 5% each year on its own.
sell-title = Sales
sell-buy = Buy
sell-how-many = Sell how many { $item }?  [MAX={ $max }]
sell-none = You have no { $item }.
release-title = Give Up Planets
release-no-money = Planets given up bring no money.
planets-title = New Planets
planets-none = No planets are left to settle.
planets-available = { $planets } planets can be settled.
planets-per-turn = At most { $planets } planets per turn.
planets-earnings = Yield per planet:  ore { $ore }, tourism { $tourism }, petroleum { $petroleum }.
planets-which = Planet type
planets-how-many = How many?  [MAX={ $max }]
unit-agent =
    { $count ->
        [one] spy
       *[other] spies
    }
unit-command-ship =
    { $count ->
        [one] flagship
       *[other] flagships
    }
unit-planet =
    { $count ->
        [one] planet
       *[other] planets
    }

## the Solar Bank

bank-name = First Intergalactic Bank of The Solar Realm
bank-welcome = { $bank } at your service.
bank-savings = Treasury: { $money } credits.  Savings: { $bank } credits.
bank-loan = Treasury: { $money } credits.  Debt: { $loan } credits.
bank-menu-savings = [W]ithdraw, [I]nvest, [B]onds, [D]eposit or [Q]uit?
bank-menu-loan = [L]oan, [I]nvest, [B]onds, [D]eposit or [Q]uit?
bank-deposit =
    Savings earn { $rate }% a day.
    Deposit how much?  [MAX={ $max }]
bank-repay-loan = You owe { $loan } credits at { $rate }% a year.
bank-repay = Repay how much?  [MAX={ $max }]
bank-withdraw-capped = (A treasury cannot hold more than { $limit } credits; the rest stays saved.)
bank-withdraw = Withdraw how much?  [MAX={ $max }]
bank-overdrawn = The bank will not lend you more.
bank-environmentalist = Your anti-pollution planets earn you better credit.
bank-borrow =
    Loans cost { $rate }% a year.
    Borrow how much?  [MAX={ $max }]
bank-finance-charge = The bank adds { $credits } credits of fees to the debt.
bank-yearly-payment = Each year's bill will ask { $credits } credits back.
bank-loan-sure = Take the loan
bank-loan-short = The bank could only lend part of the sum.

## investments

investments-title = Investments
investments-list = List your bonds
investments-make = Buy bonds
investments-configure = Set up your own bonds
investments-cancel = Stop selling your bonds
investments-quit = Back
investments-which = Your choice?
investments-none = You hold no bonds.
investments-header = ###  Bonds                                  Credits   Turn  Hours
invest-title = Buy Bonds
invest-entry = { $bonds } ({ $empire })
bonds-treasury = Galactic Treasury Bonds
treasury-offer = Galactic Treasury Bonds cost 8,500 credits and pay back 10,000 after { $turns } turns and at least one real hour.
invest-how-many = How many?  [MAX={ $max }]
invest-notified = You will hear from your bonds after turn { $year }.
player-offer = Each bond costs { $price } credits and pays { $payout } after { $turns } turns and at least { $hours } real hours.
invest-short = Your brokers could only get { $count } bonds.
bonds-not-offering = Your empire sells no bonds.
bonds-offer-ask = Start selling bonds
bonds-offering = Your { $bonds } sell for { $price } credits and pay { $payout } at maturity.
bonds-maturity = They mature after { $turns } turns and { $hours } real hours.
bonds-change-name = Rename your bonds
bonds-name-prompt = The bonds' name (plural):
bonds-default-name = { $empire } Bonds
bonds-price = Price of one bond?
bonds-payout = Paid back at maturity?
bonds-maturity-help = Maturity can count turns, real hours or both; 0 leaves one out.
bonds-turns = Turns before maturity?
bonds-hours = Real hours before maturity, at least?
bonds-no-maturity = A bond needs some turns or some hours before it matures.
bonds-too-profitable = The Galactic Coordinator refuses bonds that pay so much.  Lower the payback.
bonds-max = Most bonds sold at a time?
bonds-stop = Stop selling your bonds
bonds-returned = Your { $bonds } paid off: { $credits } credits went to your savings.
bonds-crashed-some = Your { $bonds } failed; only { $credits } credits came back.
bonds-crashed = Your { $bonds } are worthless!
bonds-reinvested = { $credits } credits wait at the bank: your savings are full.
notice-bond-payoff = Your bonds came due: { $credits } credits were paid to their holders.
notice-assets-sold = { "  " }Assets were sold to raise the money.

## daily maintenance

maintenance-backups = Saving a copy of the galaxy...
maintenance-lottery-won = { $empire } won the Super Daily Lottery: { $credits } credits!
masters-solar = { $empire } is today's Solar Master and gets a { $credits } credit bonus!
masters-solar-again = { $empire } stays Solar Master and gets another { $credits } credit bonus!
masters-planet = { $empire } is today's Planet Master!
masters-planet-again = { $empire } stays Planet Master!
masters-weapons = { $empire } is the new Weapons Master!
masters-weapons-pacts = { $empire } is the new Weapons Master, and its defense pacts are over!
interest-boom = The economy booms: interest rates climb to { $rate }%.
interest-raids = Pirate raids hit the banks: interest rates drop to { $rate }%.
interest-weakening = The economy weakens: interest rates fall to { $rate }%.
interest-slightly = Interest rates ease to { $rate }%.
interest-rise = Interest rates rise to { $rate }%.
today-solar-master = Solar Master today: { $empire }.
today-planet-master = Planet Master today: { $empire }.
today-weapons-master = Weapons Master today: { $empire }.
maint-later = It will be maintained when its player's session starts or ends.

## Super Daily Lottery

lottery-you-won = You won the Super Daily Lottery!
lottery-prize-banked = { $credits } credits went to your savings.
lottery-buy-ask = Buy tickets for the Super Daily Lottery
lottery-have = You hold { $tickets } tickets.
lottery-jackpot = The jackpot stands at { $credits } credits.
lottery-how-many = Tickets cost { $price } credits.  How many?  [MAX={ $max }]
lottery-bought = { $tickets } tickets for tomorrow's draw.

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
diplomacy-view = Your relations
diplomacy-propose = Propose a treaty
diplomacy-break = Break a treaty
diplomacy-quit = Back
diplomacy-which = Your choice?
diplomacy-to-whom = Which empire?
choose-empire-none = You are alone in this galaxy.
choose-empire-none-allowed = No empire can be chosen for that.
diplomacy-which-treaty = Which treaty?
diplomacy-you-weapons-master = As Weapons Master, you cannot sign defense treaties.
diplomacy-partner-weapons-master = { $empire } is the Weapons Master and cannot sign defense treaties.
diplomacy-already-proposed = A { $treaty } for { $days } days already waits for { $empire }'s answer.
diplomacy-break-sent = Your word that the treaty is over is already on its way.
diplomacy-already-have = You already have a { $treaty } for { $days } days with { $empire }.
diplomacy-replace = Replace it
diplomacy-days = For how many days?  [MAX={ $max }]
diplomacy-custom-help =
    A Custom Treaty sets the share of soldiers and heavy cruisers each side sends
    when the other is attacked: 60% in all, at most.
diplomacy-custom-soldiers = Share of soldiers, %:
diplomacy-custom-cruisers = Share of cruisers, %:
diplomacy-provides = Defense: { $soldiers }% of the soldiers, { $cruisers }% of the cruisers.
diplomacy-proposed = { $treaty } proposed for { $days } days.
diplomacy-cancel-proposal = Your { $treaty } still waits for { $empire }'s answer.  Withdraw it
diplomacy-no-relations = You have no treaty with { $empire }.
diplomacy-already-broken = Your word that the treaty is over is already on its way.
diplomacy-break-word = Word that the treaty is over is on its way.
relations-title = Your relations
relations-entry = { $empire }: { $treaty }, { $days } days left.
relations-proposed-to-you = (waits for your answer)
relations-rejected = (refused)
relations-accepted = (accepted)
relations-broken = (broken)
relations-proposed = (waits for their answer)
relations-none = You have no relations with other empires.
treaty-accepted-by = { $empire } signed the { $treaty }.
treaty-rejected-by = { $empire } turned down your treaty.
treaty-broken-by = { $empire } broke its treaty with you!
treaty-proposal = { $empire } offers a { $treaty } for { $days } days.
treaty-involves = Defense: { $soldiers }% of the soldiers, { $cruisers }% of the cruisers.
treaty-accept = Sign it
treaty-accepted = Signed.
treaty-rejected = Refused.
treaty-made-neutrality = As Weapons Master you can only sign it as a Neutrality treaty.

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
trade-item-money = Credits
trade-item-food = Food
trade-item-agents = Agents
trade-item-cruisers = Heavy cruisers
trade-item-carriers = Carriers
trade-nothing = nothing
trade-to-whom = To which empire?
trade-your-offer = What you send
trade-your-demands = What you ask
trade-offer-header = { "    " }Item                    Sending         Owned
trade-demand-header = { "    " }Item                      Asked
trade-which-item = Which item?  [Enter=done]
trade-new-send = How many { $item } to send?  [MAX={ $max }]
trade-new-demand = How many { $item } to ask?  [MAX={ $max }]
trade-fleet-requires = The fleet needs { $carriers } carriers.
trade-more-carriers = You are { $carriers } carriers short.
trade-not-enough-carriers = Not enough carriers for this fleet.
trade-send = Send the deal
trade-sent = The trading fleet is on its way.
trade-received = { $empire } offers a deal:
trade-terms = They send { $offer } and ask { $demand }.
trade-in-protection = You cannot trade while under protection; the deal goes back.
trade-cannot-pay = You cannot pay what they ask yet.
trade-keep-or-reject = [K]eep it for later or [R]efuse it?
trade-no-relations = You no longer have a treaty with them; the deal goes back.
trade-accept = [Y]es, [N]o or [I]gnore for now?
trade-accepted-by = { $empire } took your deal.
trade-rejected-by = { $empire } turned down your deal.
trade-returned = A trading fleet came back undelivered.

## attacks

attack-title = Attack
attack-conventional = Invade
attack-guerilla = Guerilla ambush
attack-pirate-raid = Raid the pirates
attack-pirate-spy = Spy on the pirates
attack-nuclear = Nuclear strike
attack-chemical = Chemical warfare
attack-psionic = Psionic strike
attack-quit = Back
attack-which = Your choice?
attack-whom = Which empire?
attack-no-nuclear = You have no nuclear bomb.
attack-no-chemical = You have no chemical weapons.
attack-no-psionic = You have no psionic bomb.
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
raid-no-teams = There are no pirate teams.
raid-teams-title = Pirate teams
raid-which = Which team?
raid-fleet = Choose your raiding fleet:
raid-credits = Credits to spend
raid-soldiers = Soldiers
raid-fighters = Fighters
raid-cruisers = Heavy cruisers
raid-ask = { $item }:{ " " }
raid-ask-max = { $item } (up to { $max }):
raid-won = You lost { $units }, and { $how } the { $pirate }.
raid-slaughtered = wiped out
raid-crushed = crushed
raid-humiliated = routed
raid-defeated = beat
raid-captured = Your fleet brings home { $plunder }.
raid-failed = You lost { $units } and could not beat the { $pirate }.
pirate-spy-title = What your spies know of the pirates
pirate-spy-header = Team                                Planets  Net Worth
pirate-spy-row = { $planets }  { $net_worth }
attack-protected = { $empire } is under protection and cannot be attacked.
attack-have-treaty = You have a { $treaty } with { $empire }.
attack-neutrality = Your neutrality treaty forbids the attack.
attack-allied = Break your treaty first (Diplomacy) before attacking an ally.
attack-collapsed = That empire has fallen already.
attack-continue = Attack anyway
attack-need-defense = Leaving protection takes at least 200 defense stations.
attack-need-soldiers = Leaving protection takes at least 200 soldiers.
attack-too-small = Leaving protection takes at least 200 planets.
attack-void-protection = Attacking ends your protection.  Go ahead
attack-short-both = { "  " }You lack the generals and carriers to lead your whole army.
attack-short-generals = { "  " }You lack the generals to lead all your soldiers.
attack-short-carriers = { "  " }You lack the carriers to move all your fighters.
attack-take-soldiers = Soldiers to send?  [MAX={ $max }]
attack-take-fighters = Fighters to send?  [MAX={ $max }]
attack-take-light-cruisers = Light cruisers to send?  [MAX={ $max }]
attack-take-heavy-cruisers = Heavy cruisers to send?  [MAX={ $max }]
attack-aborted = Attack called off.
attack-drafted = { $soldiers } soldiers are called up.
attack-allies-send = { $empire }'s allies send { $soldiers } soldiers and { $cruisers } heavy cruisers.
attack-won = Victory!
attack-captured = You take { $planets } planets and { $credits } credits.
attack-wiped-out = { $empire } is wiped out!
attack-lost = Defeat.
attack-you-lost = Your losses: { $units }.
attack-they-lost = { $empire }'s losses: { $units }.
invaded-demolished = { $empire } crushed your empire and spread terror everywhere!
invaded-devastation = { $empire } invaded and laid your empire waste!
invaded-damage = { $empire } hit your lands hard in a fierce attack.
invaded-defeated = { $empire } attacked and beat your forces.
invaded-repelled = { $empire } attacked, but your forces drove them back.
invaded-unable = { $empire } tried to invade but could not break through.
invaded-feeble = { $empire } made a weak attempt at an invasion.
invaded-taken = You lost { $planets } planets and { $credits } credits.
invaded-losses = Your losses: { $units }.
ally-defended = Your troops helped { $ally } against { $empire } and lost { $units }.
guerilla-you-have = You have { $soldiers } soldiers.
guerilla-send = Soldiers to send?  [MAX={ $max }]
guerilla-withdraw = Withdraw after losing how many?  [MAX={ $max }]
guerilla-battle = The fighting begins...
guerilla-success = The enemy is weakened, and nobody knows it was you.
guerilla-riots = Riots break out in their empire.
guerilla-discovered = You were found out, and { $empire } knows it.
guerilla-you-lost = { $soldiers } of your soldiers died.
ambushed-secret = Unknown forces ambushed your empire!  { $soldiers } of your soldiers died.
ambushed-by = { $empire } ambushed your empire!  { $soldiers } of your soldiers died.
nuclear-warning = The Galactic Coordinator outlawed nuclear weapons and will be furious.  Drop the bomb
nuclear-booby-trapped = The bomb was booby-trapped: { $planets } of your own planets are gone!
nuclear-destroyed = The bomb destroyed { $planets } planets.
nuked-by = { $empire }'s nuclear bomb destroyed { $planets } of your planets.
chemical-warning = The Galactic Coordinator outlawed chemical weapons and will be furious.  Use them
chemical-sabotaged = Their { $agents } agents sabotaged the weapon: { $millions } million of your own people died!
chemical-killed = { $millions } million civilians died.
gassed-by = { $empire }'s chemical weapons killed { $millions } million of your people.
gassed-sabotaged = Your agents sabotaged { $empire }'s chemical weapon before it hit you!
psionic-sure = Use the psionic bomb
psionic-done = { $empire } falls into a coup.
psionic-by = { $empire }'s psionic bomb threw your empire into a coup.

## covert operations

covert-title = Covert Operations
covert-spy = Spy
covert-insurgent-aid = Arm the insurgents
covert-set-up = Frame an empire
covert-dissension = Spread dissension
covert-demoralize = Demoralize the troops
covert-bombing = Bomb the food stores
covert-infiltration = Infiltrate
covert-hostages = Take hostages
covert-bribe = Bribe a spy
covert-quit = Back
covert-you-have =
    Treasury: { $money } credits; { $agents ->
        [one] { $agents } covert agent
       *[other] { $agents } covert agents
    }.
    Your choice?
covert-which = Your choice?
covert-whom = Which empire?
covert-set-up-attacker = Who should seem to attack?
covert-set-up-defender = And whom should they seem to attack?
covert-no-sense = An empire cannot attack itself.
covert-cannot-afford = You cannot pay for that.
covert-no-agents = You have no covert agents.
covert-already = You have already done that to that empire this turn.
covert-already-once = You have already done that to that empire, and it can be done only once.
covert-chance = Odds: { $chance }.
covert-continue = Go ahead
chance-nonexistent = none
chance-very-slim = very slim
chance-slim = slim
chance-unfavorable = poor
chance-fair = even
chance-favorable = fair
chance-good = good
chance-fairly-good = very good
chance-almost-certain = almost certain
covert-executed = Your agent was caught and executed.
covert-spy-success = Your spy reports:
covert-already-top = That empire is already { $state }.
covert-insurgency-raised = The insurgents of { $empire } now stand at { $state }.
covert-bombed-all = All their food went up in flames.
covert-bombed-some = Part of their food went up in flames.
covert-blew-up = Your agent died in the explosion.
covert-electrocuted = Your agent was caught on the wires and died.
infiltration-title = Infiltration
infiltration-intercept = Read their messages
covert-spy-planted = Your spy is in place: it will report their next message.
infiltration-status = Learn their treaties
covert-sent-set-up = An agent is on the way to make { $empire } believe { $framed } attacked.
covert-sent-dissension = An agent is on the way to { $empire } to spread dissension.
covert-sent-demoralize = An agent is on the way to { $empire } to demoralize the troops.
covert-sent-hostages = An agent is on the way to { $empire } to take hostages.
caught-spying = A spy from { $empire } was caught and executed.
caught-insurgents = An agent from { $empire } arming your insurgents was caught and executed.
caught-bombing = An agent from { $empire } was caught before bombing your food stores.
caught-relations = An agent from { $empire } was caught prying into your treaties.
caught-intercept = A covert agent of { $empire } was caught spying on your messages and killed!
covert-bribe-already = One of their agents already works for you.
covert-bribe-no-agents = They have no agent left to bribe.
covert-bribed = An agent of { $empire } now works for you.
covert-agent-executed = Your agent was caught and executed!
caught-bribe = An agent of { $empire } was caught trying to bribe one of yours, and was shot!
double-title = Alert: double agents
double-alert = Your intelligence service believes at least one of your covert agents secretly works for another empire.
double-money = You have { $credits } credits.
double-find = Hunt for double agents
double-eliminate = Get rid of all your agents
double-bribe = Turn a double agent
double-ignore = Do nothing
double-entry = { $label }  ({ $credits } credits)
double-cannot-afford = You cannot afford that!
double-sure = Really
double-found = You caught an agent working for { $empire }.
double-found-total =
    { $count ->
        [one] { $count } double agent caught in all.
       *[other] { $count } double agents caught in all.
    }
double-killed =
    { $count ->
        [one] { $count } double agent died with the others.
       *[other] { $count } double agents died with the others.
    }
double-hired = A double agent now works for you in { $empire }'s empire.
caught-dissension = An agent from { $empire } spreading dissension was caught and executed.
caught-demoralize = An agent from { $empire } was caught tampering with your troops.
caught-hostages = An agent from { $empire } was caught before taking hostages.
caught-set-up = An agent from { $empire } was caught faking an attack by { $framed }.
bombed-food = A bomb destroyed food stores!
mission-dissension = Propaganda turned { $soldiers } soldiers against you.
mission-demoralized = Strange shipments of alcohol have demoralized your troops.
mission-ransom = Terrorists took hostages: you paid { $credits } credits of ransom.
mission-set-up = { $empire } attacked you!
result-dissension = Your agent turned { $soldiers } soldiers of { $empire } against their rulers.
result-dissension-failed = Your agent could not spread dissension in { $empire }.
result-demoralize = Your agent demoralized the troops of { $empire }.
result-demoralize-failed = Your agent could not demoralize the troops of { $empire }.
result-hostages = Your agent took { $credits } credits of ransom from { $empire }.
result-hostages-failed = Your agent could not take hostages in { $empire }.
result-set-up = Your agent made { $empire } believe { $framed } attacked.
result-set-up-failed = Your agent was caught framing { $empire } and executed.

## random events (turn step 9)

research-0 = Better mining methods raise ore output!
research-1 = Progress in mining raises ore output!
research-2 = New mining machines raise ore output!
research-3 = A new mine raises ore output!
research-4 = A marketing miracle fills your tourist planets!
research-5 = A big advertising campaign brings more tourists!
research-6 = Special discounts bring new tourists to your planets!
research-7 = Two-for-one deals draw tourists to your empire!
research-8 = Your advertisers flood the galaxy with mail about your tourist spots!
research-9 = A new attraction makes your tourist planets more popular!
research-10 = A new attraction is a complete failure!
research-11 = A new attraction makes your tourist planets more popular!
research-12 = A new attraction makes your tourist planets more popular!
research-13 = Your universities hire new professors!
research-14 = Your university hires Dr. Brains!
research-15 = Your university hires Dr. Disector!
research-16 = Your university hires Dr. Doom!
research-17 = Your university hires Dr. Crusher!
research-18 = Your university hires Mr. Rogers!
research-19 = Your university hires Bill Gates!
research-20 = New pesticides save crops from insects!
research-21 = Growth chemicals raise food output!
research-22 = New farm machines raise food output!
research-23 = Advances in farming raise crop yields!
research-24 = A new fort raises the output of your supply planets!
research-25 = New training grounds raise military output!
research-26 = Newly found substances help fight pollution!
research-27 = A gentle solar wind helps your anti-pollution planets clear the dust!
research-28 = A new attraction makes your tourist planets more popular!
research-29 = A new attraction makes your tourist planets more popular!
research-30 = A new attraction makes your tourist planets more popular!
research-31 = New mass transit boosts urban trade!
research-32 = New roads boost urban trade!
research-33 = New subways boost urban trade!
research-34 = Transporters boost urban trade!
research-35 = Maglev trains boost urban trade!
research-36 = Hovercraft boost urban trade!
research-37 = Moving walkways boost urban trade!
research-38 = New highways boost urban trade!
research-39 = Monorails boost urban trade!
research-40 = Space elevators boost urban trade!
event-mothership = Your research planets have built a mothership: it carries 100,000 fighters into battle.
event-agents-killed = Too many spies: { $agents } covert agents die in fights among themselves.
event-generals-killed = Too many generals: { $generals } of them die in fights among themselves.
event-leader-0 = Amit Patel
event-leader-1 = Emperor Reko
event-leader-2 = Bill Clinton
event-leader-3 = Gengher Kahn
event-leader-4 = King Jello
event-leader-5 = a talking horse
event-leader-6 = Ziggy the Dinosaur
event-leader-sysop = the Sysop
event-revolt = Led by { $leader }, { $planets } planets rise up and leave your empire.
event-credits-stolen = The { $pirate } stole { $credits } credits!
event-cruisers-stolen = The { $pirate } stole { $cruisers } cruisers.
event-aunt-edna = Aunt Edna sends you { $cruisers } cruisers!
event-tax-riots = Tax riots kill { $millions } million people!
event-violence = Violence spreads in your empire!
event-food-eaten-0 = Velociraptors ate { $megatons } megatons of food!
event-food-eaten-1 = A crop disease ruined { $megatons } megatons of food!
event-food-eaten-2 = Arcadian locusts devour { $megatons } megatons of food!
event-food-eaten-3 = Amit Patel gulped down { $megatons } megatons of food!
event-food-eaten-4 = The Sysop got hungry and ate { $megatons } megatons of food!
event-food-stolen = The { $pirate } stole { $megatons } megatons of food!
event-harsh-weather = Bad weather ruined { $megatons } megatons of food.
event-birthday-0 = potatoes and onions
event-birthday-1 = carrots and peas
event-birthday-2 = salad greens
event-birthday-3 = candy bars
event-birthday-4 = cheese
event-birthday = Happy birthday! You got { $megatons } megatons of { $food }.
event-pumping-accident = A pumping accident released { $exatons } exatons of toxic fumes.
event-advisor-burped = One of your advisors burped: { $exatons } exatons of toxic fumes.
event-deserters = { $soldiers } soldiers leave your training camps.
event-recruits = { $soldiers } volunteers join your army.
event-general-captured = The { $pirate } captured one of your generals.
event-general-hanged = One of your generals lost a game of Solar Hangman, and was hanged.
event-general-bungee = One of your generals was lost bungee-jumping off the cliffs of Raekel IV.
event-agents-captured = The { $pirate } captured { $agents } covert agents.
event-soldiers-forced = The { $pirate } forced { $soldiers } of your soldiers into their ranks.
event-disaster =
    { $planets ->
        [one] You lost a planet: { $how }!
       *[other] You lost { $planets } planets: { $how }!
    }
event-disaster-0 = a tear in space-time
event-disaster-1 = a supernova
event-disaster-2 = a hungry sysop
event-disaster-3 = a nebula collapsing
event-disaster-4 = a BBS crash
event-disaster-5 = a black hole
event-disaster-6 = a war between planets
event-disaster-7 = a one-eyed purple planet eater
event-disaster-8 = a Federation starship towed them away
event-disaster-captured = the { $pirate } took them
trader-0 = a shady trader
trader-1 = Bauk'ar de Gorash
trader-2 = Torras Ysarr
trader-3 = a well-dressed trader
trader-4 = Diku Mudd
trader-nuclear = { $trader } offers to sell you a nuclear bomb!
trader-nuclear-buy = Buy it for 3,000,000 credits
trader-nuclear-bought = You now own a nuclear bomb.
trader-nuclear-short = You cannot afford it.
trader-chemicals = A trader offers you a barrel of chemicals for chemical warfare.
trader-chemicals-buy = Buy it for 1,000,000 credits
trader-chemicals-bought = You now own a barrel of chemicals.
trader-chemicals-short = You cannot afford it.
trader-psionic = A smuggler offers you a psionic bomb.
trader-psionic-buy = Buy it for { $credits } credits
trader-psionic-bought = You now own a psionic bomb.
trader-psionic-short = You cannot afford it.
trader-withdraw = Take the money from the bank

## messages (turn steps 18..20, Galaxy Menu 6 and 7)

menu-read-messages = [6] Read your messages
menu-send-messages = [7] Write a message
msg-none = No messages for you.
msg-from = From:    { $empire }
msg-to = To:      { $empires }
msg-flags = Marked:  { $flags }
msg-flag-anonymous = (anonymous)
msg-flag-public = (public)
msg-anonymous-name = <Anonymous>
msg-public-to = (everyone)
msg-all = Every empire
msg-spy = { "    " }(intercepted by your spy)
msg-ask = [R]eply, [Q]uote and reply, or [D]elete?  [Enter=Keep]
msg-public-ask = [D]elete or [K]eep?
msg-reply-public = Post your reply for everyone
msg-reply-copy = Copy the other readers too
msg-reply-author = Send it to the anonymous author too
msg-no-one = Your reply would reach no one.
msg-destinations = To: { $empires }
msg-choose = Which empires? (letters, Z for all, ? to list, * to post for everyone, Enter when done)
msg-lines = Up to { $lines } lines; a line with /S sends it.
msg-commands = Commands:  /S send  /A abandon  /L list  /C clear
msg-sure = Sure?
msg-aborting = Message abandoned.
msg-list = So far:
msg-cleared = Cleared; start again.
msg-ask-anonymous = Send it anonymously
msg-ask-days = For how many days should the post stay up?
msg-sent = Sent.
turn-end-ask = Before the turn ends: { $choices }, or [N]othing?
turn-end-attack = [A]ttack
turn-end-trade = [T]rade
turn-end-message = write a [M]essage
turn-end-only-attack = Attack before the turn ends
turn-end-only-trade = Trade before the turn ends
turn-end-only-message = Write a message before the turn ends

## news (Galaxy Menu 2 and 3)

menu-new-news = [2] Latest news
menu-daily-news = [3] News by day
news-new-since = News since { $date }:
news-which-day = Which day's news? (0 = today, up to 9 days back, Enter to stop)
news-days =
    { $days ->
        [0] Today
        [one] Yesterday
       *[other] { $days } days ago
    }
news-missing = No news is kept from { $days } days ago.
news-bullet = { " " }*{ " " }
news-star-title = { "   " }The Galactic Star  —  { $date }
news-star-rule = ___________________________________________________________________________
news-bob-title = { "   " }Farmer Bob's Guide to the Galaxy  —  yearly edition
news-bob-rule = ───────────────────────────────────────────────────────────────────────────
news-rahad-title = { "   " }Centurion Rahad's Galactic Times  —  { $date }
news-rahad-rule = ═══════════════════════════════════════════════════════════════════════════
news-crops-0 = Crops look good this year.
news-crops-1 = A space storm in this part of the galaxy could ruin the harvests!
news-crops-2 = Remember to eat your broccoli!
news-farm-0 = A fine year ahead for the sheep farmers of Arcadia.
news-farm-2 = Too many Regalian redfoxes: fur prices may drop.
news-farm-3 = No news is good gnus.
news-tollway = Work on galactic tollway { $number } may trouble the onyx grazing planets of Unkulia.
news-rahad-returns = Centurion Rahad is out of retirement and runs this paper now.
news-military-0 = The Yip keep improving their weapons, to the Galactic Coordinator's dismay.
news-military-2 = Fighting in the inner Antarean sector may push up arms prices.
news-science-station = Science Station { $station } is becoming a military outpost.
news-military-target = { $empire } looks like an easy military target.
news-strong-opponent = { $empire } would be a tough opponent.
news-united-offense = The models say a joint attack could bring down { $empire }.
news-all-quiet = Nothing is happening, sadly.
news-rahad-retiring = Centurion Rahad is thinking of retiring!
news-reko-0 = The Galactic Coordinator has stolen Reko's car!
news-reko-1 = Covert agents have kidnapped Reko's daughter!
news-reko-2 = Word is that Emperor Reko has made Abraham Lincoln his heir!
news-perot = Ross Perot speaks out against free trade agreements.
news-galaxy-0 = Pirates spread terror across the galaxy; more at 11.
news-galaxy-1 = Bankers complain that far fewer loans are being taken.
news-galaxy-2 = Lottery officials caught rigging the draw!
news-galaxy-3 = Investments are said to be a good buy.
news-star-bankrupt = The Galactic Star is close to going bankrupt.  Will another paper take over?
news-pulverized = { $attacker } crushed { $victim }.
news-devastated = { $attacker } devastated { $victim }.
news-demolished = { $attacker } smashed { $victim }.
news-invaded = { $attacker } invaded { $victim }.
news-defeated = { $attacker } beat { $victim }.
news-completely-destroyed = { $attacker } wiped out { $victim }.
news-unsuccessfully-attacked = { $attacker } attacked { $victim } and failed.
news-ambush = { $attacker } tried a guerilla raid on { $victim }.
news-own-nuke = { $empire } was hit by its own nuclear bomb!
news-nuked = { $victim } was hit by a nuclear bomb; { $attacker } sent it.
news-own-gas = The ruler of { $empire } gassed { $millions } million of its own people!
news-gassed = { $attacker } gassed civilians in { $victim }.
news-psionic = { $attacker } hit { $victim } with a psionic bomb.
news-raided = { $empire } raided the { $pirate }.
news-raid-failed = { $empire } raided the { $pirate } and failed.
news-caught-insurgents = { $by } was caught stirring up insurgents in { $target }!
news-caught-dissension = { $by } was caught spreading dissension in { $target }.
news-caught-demoralize = { $by } was caught demoralizing the troops of { $target }.
news-caught-hostages = { $by } was caught trying to take hostages in { $target }.
news-caught-set-up = { $by } was caught trying to set { $framed } and { $target } against each other.
news-civil-war = { $empire } has been torn by a great civil war!
news-game-reset = The game has started over.
