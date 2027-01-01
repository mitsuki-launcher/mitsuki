.pragma library

var TIERS = {
    daikichi: { kanji: "大吉" },
    kichi:    { kanji: "吉"   },
    chukichi: { kanji: "中吉" },
    shokichi: { kanji: "小吉" },
    suekichi: { kanji: "末吉" },
    kyo:      { kanji: "凶"   }
}

var BOUNCED_HOURS = 0.5
var FUNNY_HOURS = 67
var DAY_MS = 86400000

var WELL_WORN_STEPS = [
    { hours: 1000, tier: "suekichi", reason: "beyondHelp" },
    { hours: 500,  tier: "suekichi", reason: "nothingElse" },
    { hours: 250,  tier: "suekichi", reason: "addicted" },
    { hours: 100,  tier: "suekichi", reason: "wellWorn" }
]

var RECENT_STEPS = [
    { hours: 40, tier: "kichi",    reason: "growingHabit" },
    { hours: 10, tier: "chukichi", reason: "fallingInLove" },
    { hours: 0,  tier: "shokichi", reason: "barelyStarted" }
]

function daysSince(iso) {
    var ts = Date.parse(iso || "")
    return ts ? (Date.now() - ts) / DAY_MS : -1
}

function stepFor(steps, hours) {
    return steps.find(step => hours >= step.hours)
}

function readingFor(game) {
    var hours = Number(game && game.playtime) || 0
    var days = daysSince(game && game.lastPlayed)

    if (Math.floor(hours) === FUNNY_HOURS) return { tier: "daikichi", reason: "funnyNumber" }
    if (hours <= 0 && days < 0) return { tier: "daikichi", reason: "untrodden" }
    if (hours < BOUNCED_HOURS && days >= 0) return { tier: "kyo", reason: "turnedBack" }
    if (days < 0) return { tier: "kichi", reason: "noRecord" }
    if (days >= 365) return { tier: "chukichi", reason: "aYearGone" }
    var wellWorn = stepFor(WELL_WORN_STEPS, hours)
    if (wellWorn) return wellWorn
    if (days >= 90) return { tier: "kichi", reason: "seasonsPassed" }
    if (days >= 14) return { tier: "shokichi", reason: "awhileBack" }
    if (days < 2) return { tier: "suekichi", reason: "justHere" }
    return stepFor(RECENT_STEPS, hours)
}

function pick(pool) {
    if (!pool || pool.length === 0) return -1
    return pool[Math.floor(Math.random() * pool.length)]
}
