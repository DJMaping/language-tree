import { dict } from '../own.js';
/**
 * More of English for the translator (DJ, 31 Oct 2026: "I want to basically
 * be able to type a sentence and have it in that language and in that text,
 * like a proper translator"). Measured against the 12,000 commonest English
 * words (wordfreq), the translator knew 58% of the first thousand and a third
 * of the first five thousand. Three things here close most of the gap
 * without a single new word in any language:
 *
 *   SENSES    English words with no meaning of their own in the lexicon,
 *             said with the ones it has, as a translator would: "maybe" is
 *             "perhaps", "everyone" is "all people", "together" is "with
 *             each other", "during" is "in";
 *   SYNONYMS  English words for a meaning the lexicon already has under
 *             another word ("permit" is "allow", "leader" is "chief");
 *   SUFFIXES  English derivation read back to its base: "leader" is the
 *             language's "one who leads", "golden" its "of or like gold",
 *             "darkness" its "darkness" (lexicon/derivation.js), coined
 *             afresh with the language's own affix where it has not made
 *             that word (translate.js coinDerived).
 *
 * The rest (words the world needs and the lexicon has no root for) are new
 * concepts (lexicon/wider.js).
 */

/**
 * Words and phrases said with others the analyser reads (applied to the
 * lower-cased sentence, longest first). An empty string drops the word.
 */
export const SENSES = dict({
    'long ago': 'in the old days', 'once upon a time': 'in the old days', 'a long time ago': 'in the old days',
    'no one': 'no person', 'nobody': 'no person', 'everyone': 'all people', 'everybody': 'all people', 'everything': 'all things',
    'anyone': 'someone', 'anybody': 'someone', 'somebody': 'someone', 'anything': 'something', 'others': 'other people',
    'at last': 'finally', 'at first': 'in the beginning', 'in turn': 'then', 'at once': 'soon', 'once a year': 'every year', 'once a month': 'every month', 'once a week': 'every week', 'once a day': 'every day', 'get lost': 'lose the way', 'gets lost': 'loses the way', 'got lost': 'lost the way', 'getting lost': 'losing the way', 'as far as': 'to', 'get married': 'marry', 'gets married': 'marries', 'got married': 'married', 'getting married': 'marrying', 'upwards': 'higher', 'upward': 'higher', 'downwards': 'lower', 'downward': 'lower', 'short-lived': 'short', 'long-lived': 'long', 'far away': 'far', 'make up': 'make', 'makes up': 'makes', 'made up': 'made', 'making up': 'making',
    'take place': 'happen', 'takes place': 'happens', 'took place': 'happened', 'taking place': 'happening', 'taken place': 'happened',
    'another': 'an other', 'else': 'other',
    'myself': 'self', 'yourself': 'self', 'himself': 'self', 'herself': 'self', 'itself': 'self', 'ourselves': 'self', 'yourselves': 'self', 'themselves': 'self', 'oneself': 'self',
    'one another': 'each other',
    'maybe': 'perhaps', 'probably': 'perhaps', 'possibly': 'perhaps', 'might': 'perhaps',
    'really': 'very', 'truly': 'very', 'extremely': 'very', 'highly': 'very', 'so very': 'very',
    'too': 'also', 'as well': 'also', 'besides': 'also',
    'just': 'only', 'merely': 'only', 'simply': 'only',
    'though': 'although', 'nevertheless': 'however', 'yet': 'but', 'not yet': 'still not',
    'whether': 'if', 'since': 'because', 'so that': 'because', 'therefore': 'thus', 'so': 'thus', 'such': 'thus', 'hence': 'thus',
    'ever': '', 'indeed': '', 'actually': '', 'certainly': '', 'surely': '', 'of course': '', 'anyway': '',
    'during': 'in', 'within': 'inside', 'upon': 'on', 'onto': 'on', 'among': 'between', 'amongst': 'between', 'along': 'through', 'via': 'through',
    'against': 'with', 'till': 'until', 'toward': 'towards', 'per': 'for', 'beyond': 'behind', 'beside': 'near', 'next to': 'near', 'including': 'with', 'alongside': 'with',
    'twice': 'two times', 'is over': 'finished', 'was over': 'finished', 'are over': 'finished', 'were over': 'finished',
    'cannot': 'can not', 'dont': 'do not', 'gonna': 'going to', 'wanna': 'want to', 'gotta': 'must', 'at least': '', 'either': '', 'neither': 'not', 'nor': 'and not',
    'due to': 'from', 'because of': 'from', 'according to': 'like', 'further': 'more', 'furthermore': 'also', 'moreover': 'also', 'plus': 'and', 'throughout': 'through',
    'whatever': 'something that', 'whoever': 'someone who', 'whenever': 'when', 'wherever': 'where', 'currently': 'now', 'nowadays': 'now', 'daily': 'every day', 'eventually': 'later',
    'afterwards': 'later', 'meanwhile': 'then', 'otherwise': 'or', 'completely': '', 'absolutely': '', 'definitely': '', 'literally': '', 'fully': '', 'directly': '',
    'mostly': '', 'mainly': '', 'largely': '', 'exactly': '', 'basically': '', 'essentially': '', 'obviously': '', 'clearly': '', 'honestly': '', 'seriously': '',
    'last year': 'last_year', 'next year': 'next_year',
    'quadrennial': 'every four years', 'biennial': 'every two years', 'annual': 'every year', 'the finals': 'the last matches', 'runners-up': 'second', 'runner-up': 'second', 'elsewhere': 'in other places', 'whilst': 'while', 'sufficient': 'enough', 'hundreds of': 'many', 'initially': 'at first', 'amid': 'between', 'dignitaries': 'important people', 'onwards': '', 'respective': '', 'millennium': 'thousand years', 'matchday': 'match', 'excluding': 'without', 'thousands of': 'many', 'jointly': 'together', 'annually': 'every year', 'respectively': '', 'northwest': 'north west', 'northeast': 'north east', 'southwest': 'south west', 'southeast': 'south east', 'as at': 'in', 'in perpetuity': 'forever', 'second-placed': 'second', 'third-placed': 'third', 'fourth-placed': 'fourth', 'last-placed': 'last', 'extra time': 'more time', 'mountain range': 'mountains', 'worldwide': 'in all the world', 'yellows': 'yellow cards', 'reds': 'red cards', 'per capita': 'for each person', 'as of': 'in', 'hat-trick': 'three goals', 'third-place': 'third', 'goalscoring': 'goal', 'densely populated': 'dense', 'sparsely populated': 'sparse', 'most populous': 'largest', 'populous': 'large', 'populated': 'settled', 'octagonal': 'with eight sides', 'stylised': 'drawn', 'de facto': 'real', 'de jure': 'legal', 'internationals': 'international matches', 'friendlies': 'friendly matches', 'overseen': 'led', 'oversaw': 'led', 'bicameral': 'of two houses', 'unicameral': 'of one house', 'industrialised': 'industrial', 'centralised': 'central', 'underwent': 'suffered', 'undergone': 'suffered', 'withdrawn': 'left', 'overthrew': 'drove out', 'overthrown': 'driven out', 'endangered': 'threatened', 'underground': 'under the ground', 'northwestern': 'northern western', 'northeastern': 'northern eastern', 'southwestern': 'southern western', 'southeastern': 'southern eastern', 'per cent': 'percent', 'life expectancy': 'length of life', 'apiece': 'each', 'thermonuclear': 'nuclear', 'intercontinental': 'international', 'peacekeeping': 'keeping the peace', 'savana': 'savanna', 'savanas': 'savannas', 'overran': 'conquered', 'overrun': 'conquered', 'warring': 'fighting', 'freshwater': 'fresh water', 'expelled': 'drove out', 'situated': 'located', 'took charge of': 'led', 'take charge of': 'lead', 'takes charge of': 'leads', 'taking charge of': 'leading', 'taken charge of': 'led', 'modern-day': 'modern', 'present-day': 'modern', 'normalised': 'made normal', 'normalising': 'making normal', 'normalized': 'made normal', 'totalled': 'reached', 'totalling': 'reaching', 'totaled': 'reached', 'centralized': 'central', 'industrialized': 'industrial', 'derived from': 'coming from', 'economics': 'economy',
    // "I am lost": I lost the way, as most languages say it; "excuse me": forgive me
    'i am lost': 'i lost the road', 'we are lost': 'we lost the road', 'excuse me': 'forgive me', 'straight on': 'straight',
    // "took the lead" in a match is going ahead, not the metal; "health care" the modern word; a military base an army's camp
    'took the lead': 'went ahead', 'take the lead': 'go ahead', 'takes the lead': 'goes ahead', 'taking the lead': 'going ahead', 'taken the lead': 'gone ahead',
    // "goals scored" in a table of tiebreakers is the goals; "tends to be" usually is; "as with other cities" like them
    // "the empire stretched from the sea to the mountains": reached; "referred to as Cesen": called
    'stretched from': 'reached from', 'stretches from': 'reaches from', 'stretch from': 'reach from', 'stretching from': 'reaching from',
    'referred to as': 'called', 'refer to as': 'call', 'refers to as': 'calls',
    'in support of': 'for', 'goals scored': 'goals', 'wherein': 'where', 'net zero': 'zero', 'in accordance with': 'like', 'despite having': 'despite', 'until recently': 'recently', 'semi-desert': 'dry', 'semi-arid': 'dry', 'one-sided': 'unequal', 'superpower': 'great power', 'superpowers': 'great powers', 'in return for': 'for', 'such as': 'like', 'mid-sized': 'middle', 'medium-sized': 'middle', 'based on': 'from', 'globally': 'in the world', 'armed forces': 'army', 'metric tons': 'tonnes', 'metric tonnes': 'tonnes',
    'in advance': 'earlier', 'pre-tournament': 'earlier', 'urban agglomeration': 'urban area', 'agglomeration': 'area',
    'checkered': 'harmed', 'chequered': 'harmed',
    // the World Cup pages' own: a shoot-out is kicking from the spot; a ball "branded" is called; "the table below" this one
    'penalty shoot-out': 'penalty kicking', 'penalty shoot-outs': 'penalty kicking', 'shoot-out': 'penalty kicking', 'shoot-outs': 'penalty kicking', 'penalty kicks': 'penalty kicking',
    'was branded': 'was called', 'were branded': 'were called', 'is branded': 'is called', 'the table below': 'this table', 'the tables below': 'these tables', 'tends to be': 'is usually', 'tend to be': 'are usually', 'tended to be': 'was usually', 'as with': 'like',
    // words of worship and of standing the languages say with others (22 Dec 2026)
    'temptation': 'desire', 'dignity': 'honour',
    'human beings': 'people', 'human being': 'person', 'ox': 'bull',
    'head-to-head record': 'results between the teams', 'head-to-head records': 'results between the teams', 'health care': 'healthcare', 'military bases': 'military camps', 'military base': 'military camp',
});

/**
 * Two-word verbs ("gave up", "looked after"; DJ, 22 Dec 2026: "work out what problems there are"). Read word by word
 * they say something else ("they gave after two days"), so each is said with the one verb it means, in the same form
 * (whole form, "-s", past, participle, "-ing"). Only those that hardly ever mean their words literally: "put on the
 * table", "went on the road" and "turned off the road" stay as they stand.
 */
const FORMS = dict({
    give: 'gives gave given giving', get: 'gets got gotten getting', wake: 'wakes woke woken waking', stand: 'stands stood stood standing', break: 'breaks broke broken breaking',
    find: 'finds found found finding', run: 'runs ran run running', grow: 'grows grew grown growing', take: 'takes took taken taking', set: 'sets set set setting', go: 'goes went gone going',
    come: 'comes came come coming', fall: 'falls fell fallen falling', tear: 'tears tore torn tearing', cut: 'cuts cut cut cutting', burn: 'burns burned burnt burning', blow: 'blows blew blown blowing',
    rise: 'rises rose risen rising', begin: 'begins began begun beginning', flee: 'flees fled fled fleeing', seek: 'seeks sought sought seeking', leave: 'leaves left left leaving', sleep: 'sleeps slept slept sleeping',
    become: 'becomes became become becoming', eat: 'eats ate eaten eating', drink: 'drinks drank drunk drinking', do: 'does did done doing', stop: 'stops stopped stopped stopping', die: 'dies died died dying',
    put: 'puts put put putting', let: 'lets let let letting', carry: 'carries carried carried carrying', hurry: 'hurries hurried hurried hurrying',
});
/** A verb's five forms, base first. */
const formsOf = (v) => [v, ...(FORMS[v]?.split(' ') ?? [`${v}${/(s|x|z|ch|sh)$/.test(v) ? 'es' : 's'}`, ...Array(2).fill(`${v}${/e$/.test(v) ? 'd' : 'ed'}`), `${v.replace(/e$/, '')}ing`])];
const TWO_WORD = [
    ['give', 'up', 'surrender'], ['give', 'back', 'return'], ['get', 'up', 'rise'], ['wake', 'up', 'wake'], ['stand', 'up', 'stand'], ['break', 'out in', 'begin', 'in'], ['break', 'down', 'break'],
    ['burn', 'down', 'burn'], ['find', 'out', 'discover'], ['run', 'away from', 'flee', 'from'], ['run', 'away', 'flee'], ['look', 'after', 'guard'], ['look', 'for', 'seek'],
    ['look', 'forward to', 'await'], ['grow', 'up', 'grow'], ['take', 'care of', 'guard'], ['take', 'part in', 'join'], ['take', 'over', 'conquer'], ['set', 'fire to', 'burn'], ['set', 'out', 'leave'],
    ['go', 'back', 'return'], ['come', 'back', 'return'], ['fall', 'asleep', 'sleep'], ['tear', 'down', 'destroy'], ['cut', 'down', 'cut'], ['blow', 'up', 'explode'],
    ['turn', 'into', 'become'], ['pass', 'away', 'die'], ['carry', 'on', 'continue'], ['carry', 'out', 'do'], ['point', 'out', 'show'], ['call', 'off', 'stop'], ['hurry', 'up', 'hurry'], ['let', 'down', 'betray'],
    ['eat', 'up', 'eat'], ['drink', 'up', 'drink'], ['leave', 'behind', 'leave'], ['put', 'out the fire', 'extinguish', 'the fire'],
];
for (const [verb, particle, said, after] of TWO_WORD) {
    const from = formsOf(verb), to = formsOf(said);
    from.forEach((f, i) => {
        // (a past that is its participle too, "cut", keeps the first; "come back" the bare verb before the participle)
        SENSES[`${f} ${particle}`] ??= `${to[i]}${after ? ` ${after}` : ''}`;
    });
}

/**
 * Whole turns of English said more plainly before anything is read, each a regular expression over the lower-cased
 * sentence and what it becomes ($1 its groups), in this order. Kept as strings so that both engines read one table
 * (scripts/engine-parity/gen-text-data.mjs). No lookbehind of changing length, and no function: Rust has neither.
 */
export const REWRITES = [
    // an obligation denied is no need, not a ban: "you do not have to pay"
    ['\\b(do|does|did) not have to\\b', '$1 not need to'],
    // "not all birds can fly", "not all birds fly": some do not
    ['^ ?not (?:all|every) ([a-z]+) (can|will|must|could|are|were|is|was|have|has)\\b', 'some $1 $2 not'],
    ['^ ?not all ([a-z]+s|people|men|women|children) ([a-z]+[^s\\W])(?<!ed)(?<!me)(?<!nt)(?= |[.!?]|$)', 'some $1 do not $2'],
    // "too old to fight": very old, and cannot
    ['\\b(am|is|are) too ([a-z]+) to (?=[a-z])', '$1 very $2 and can not '],
    ['\\b(was|were) too ([a-z]+) to (?=[a-z])', '$1 very $2 and could not '],
    ['\\b(am|is|are|was|were) too ([a-z]+)(?= ?[.!?]| ?$)', '$1 very $2'],
    // an unreal comparison: "as if she were a ghost" is like a ghost
    ['\\bas (?:if|though) (?:i|he|she|it|we|you|they) (?:were|was) (?=(?:a|an|the|my|his|her|our|your|their) )', 'like '],
    // "I wish I had a horse"
    ['\\b(i|we|you|they) wish (?:that )?\\1 had (?=[a-z])', '$1 want to have '],
    ['\\b(he|she) wishes (?:that )?\\1 had (?=[a-z])', '$1 wants to have '],
    // "if I were king": the one king there is
    ['\\bif (i|he|she|it) were (king|queen|emperor|president|chief)\\b', 'if $1 was the $2'],
    ['\\bif (i|he|she|it) were\\b', 'if $1 was'],
    // "what I want is peace"
    ['^ ?what (i|you|he|she|we|they) ([a-z]+) (is|was) ', 'the thing that $1 $2 $3 '],
    // wishes for someone: "let there be light", "long live the king", "peace be with you"
    ['\\blet there be ([a-z]+)', 'may $1 exist'],
    ['^ ?long live (.+?)(?= ?[.!?]| ?$)', 'may $1 live long'],
    ['^ ?peace be with ', 'may peace be with '],
    // the quality first: "holy is your name", "blessed are the poor"
    ['(^ ?|, )(holy|blessed|great|good|happy|sweet|bitter|strong|deep|dark|long|short|beautiful|terrible|sacred|small|cold|hard) (is|are|was|were) ((?:the|my|your|his|her|our|their) [a-z]+(?: [a-z]+)?)(?= ?[.!?]| ?$)', '$1$4 $3 $2'],
    // "the child was named after the king": given his name
    ['\\b(was|were|is|are) named (?:after|for) (.+?)(?=[,.!?]|$)', '$1 given the name of $2'],
    // "in the year 1661" is "in 1661"
    ['\\bin the year (?=\\d)', 'in '],
    // "we ran out of water": finished it (not "ran out of the house")
    ['\\b(?:ran|run) out of (?!(?:the|a|an|my|your|his|her|its|our|their|this|that|these|those)\\b)', 'finished '],
    // clothes: "put on his hat"
    ['\\bput on (?=(?:my|your|his|her|our|their) )', 'wore '],
    // a light turned on or off
    ['\\bturned off (?=the (?:light|lamp|lights|lamps)\\b)', 'extinguished '], ['\\bturn off (?=the (?:light|lamp|lights|lamps)\\b)', 'extinguish '],
    ['\\bturned on (?=the (?:light|lamp|lights|lamps)\\b)', 'kindled '], ['\\bturn on (?=the (?:light|lamp|lights|lamps)\\b)', 'kindle '],
    ['\\b([a-z]+) o\'clock\\b', '$1 hours'],
];

/** English words for a meaning the lexicon has under another word. */
export const MORE_SYNONYMS = dict({
    // a fourth pass (26 Dec 2026): everyday words still unknown in the commonest 12,000, to the nearest meaning the languages have
    impose: 'law', imposed: 'law', compromise: 'agreement', embarrass: 'shame', medication: 'medicine', binding: 'law', conviction: 'belief', depressed: 'sad', motivate: 'urge',
    wrestling: 'fight', anxious: 'worried', testament: 'see', consulting: 'opinion', diagnose: 'judge', embarrassed: 'shame', freaking: 'very', isolation: 'alone', delicate: 'good',
    criticize: 'blame', recruit: 'hire', recruitment: 'hire', inappropriate: 'bad', injection: 'needle', negotiate: 'bargain', perfection: 'good', prohibit: 'forbid', prohibited: 'forbid',
    speculation: 'think', compelling: 'strong', desperately: 'very', caution: 'care', certification: 'write', condemn: 'blame', configuration: 'make', continuously: 'always',
    explosive: 'burst', fortunate: 'lucky', frustrating: 'angry', frustration: 'anger', harmful: 'dangerous', incentive: 'gift', inclusive: 'whole', mandate: 'law', memorable: 'famous',
    portable: 'light', tuition: 'price', deceased: 'dead', detention: 'prison', explicitly: 'clear', fraction: 'part', kidnap: 'take', annoyed: 'angry', correction: 'change',
    documentation: 'write', relieved: 'happy', terrifying: 'afraid', motive: 'reason', junction: 'meeting', terrified: 'afraid', thrilled: 'happy', unconscious: 'asleep', verify: 'check',
    verified: 'check', arise: 'appear', conjunction: 'union', costly: 'expensive', implied: 'mean', litigation: 'case', merchandise: 'goods', offend: 'insult', offended: 'angry',
    readily: 'easy', thankful: 'happy', upgrade: 'improve', absorb: 'swallow', absorbed: 'swallow', delegation: 'envoy', enable: 'allow', enroll: 'join', enrollment: 'door',
    illustration: 'picture', interpret: 'tell', luckily: 'lucky', notification: 'see', upload: 'send', amaze: 'wonder', amazed: 'wonder', ambition: 'want', ammunition: 'weapon',
    automated: 'machine', charitable: 'kind', compliment: 'praise', consisted: 'make', continually: 'always', enjoyable: 'good', prescribed: 'law', renewable: 'new', terribly: 'very',
    violate: 'break', analyze: 'learn', coordination: 'law', discretion: 'care', dumped: 'throw', inevitably: 'true', mislead: 'betray', sue: 'accuse', trafficking: 'trade',
    counseling: 'opinion', destructive: 'break', embed: 'repair', hack: 'cut', critically: 'very', prompted: 'urge', render: 'give', selective: 'choice', stressful: 'hard',
    undoubtedly: 'true', abusive: 'cruel', damned: 'curse', endorse: 'agree', haunted: 'ghost', inclined: 'ready', outline: 'pull', transmit: 'send', unacceptable: 'bad',
    cooperative: 'together', lively: 'happy', tempted: 'want', clarify: 'tell', favorable: 'good', manipulate: 'betray', popped: 'burst', portray: 'show', timely: 'early',
    undergraduate: 'student', confront: 'face', promptly: 'soon', skating: 'slide', quickly: 'soon', particularly: 'especially', easily: 'easy', typically: 'often', ultimately: 'finally',
    necessarily: 'must', shortly: 'soon', rarely: 'seldom', sexy: 'beautiful', lately: 'recently', occasionally: 'sometimes', rapidly: 'soon', greatly: 'very', similarly: 'also',
    virtually: 'almost', briefly: 'soon', happily: 'happy', severely: 'very', thoroughly: 'whole', surprisingly: 'strange', presumably: 'perhaps', temporarily: 'soon', utterly: 'very',
    hugely: 'very', namely: 'especially', altogether: 'whole', overwhelming: 'very', fancy: 'beautiful', impressed: 'admire', impress: 'admire', lifestyle: 'life', cheers: 'health',
    worthy: 'good', equipped: 'ready', galaxy: 'sky', gulf: 'bay', earnings: 'wage', pump: 'pull', satisfied: 'happy', auction: 'sale', mechanism: 'machine', moderate: 'middle', pit: 'hole',
    acquisition: 'take', menu: 'list', conspiracy: 'plan (n)', convince: 'persuade', spectrum: 'range', venture: 'work', criteria: 'law', evaluation: 'judgement', excess: 'surplus',
    demonstrate: 'show', demonstrated: 'show', fluid: 'liquid', integrity: 'honour', custody: 'guard', evacuate: 'leave', delete: 'take', relate: 'tell', casual: 'loose', certified: 'agree',
    asset: 'wealth', communicate: 'tell', convicted: 'bad', distinguished: 'good', radar: 'sight', privilege: 'law', commentary: 'explanation', destiny: 'fate', ethics: 'virtue',
    excitement: 'joy', nightmare: 'dream', overnight: 'night', scenario: 'story', sustained: 'steady', uncomfortable: 'hard', accessible: 'open', advisory: 'opinion', bias: 'help',
    chill: 'cold', costume: 'clothes', examine: 'learn', grid: 'net', mixture: 'mix', patent: 'law', perception: 'sight', physician: 'healer', proceedings: 'write', pupils: 'student',
    vintage: 'old', anonymous: 'strange', aviation: 'travel', contrary: 'opposite', diabetes: 'disease', genre: 'kind', illustrated: 'pull', lease: 'rent', lens: 'glass', magnetic: 'iron',
    piss: 'urine', simultaneously: 'together', surveillance: 'watch', testimony: 'see', underlying: 'hidden', unfair: 'bad', exhibit: 'show', gentleman: 'noble', liability: 'debt',
    remarks: 'word', satisfaction: 'joy', accomplished: 'skilled', admission: 'door', barrier: 'wall', convenient: 'useful', embarrassing: 'shameful', scholarship: 'learning',
    strain: 'work', tackle: 'face', abstract: 'idea', addiction: 'habit', curve: 'bend', harsh: 'cruel', immune: 'safe', ingredients: 'part', inspection: 'seek', inventory: 'list',
    judicial: 'law', justify: 'defend', logical: 'beautiful', norm: 'custom', patrol: 'guard', peer: 'same', revised: 'change', statistical: 'number', trauma: 'hurt', zoo: 'garden',
    accordance: 'agreement', activist: 'worker', activists: 'worker', alike: 'same', applicable: 'fit', breach: 'break', cabin: 'house', companion: 'friend', consciousness: 'mind',
    corresponding: 'same', fascinating: 'interesting', flexible: 'soft', gentlemen: 'noble', infected: 'sick', mandatory: 'must', mechanics: 'machine', mere: 'only', phenomenon: 'thing',
    profession: 'make', prospect: 'hope', protective: 'guard', rookie: 'novice', valve: 'door', athletic: 'strong', authorized: 'allow', curriculum: 'lesson', electoral: 'vote',
    excessive: 'surplus', pursuit: 'hunt', prof: 'teacher', variable: 'change', adjusted: 'change', artwork: 'art', bankruptcy: 'break', closure: 'finish', cognitive: 'mind',
    competitors: 'rival', dental: 'tooth', editorial: 'opinion', enabled: 'can', entertaining: 'good', generic: 'common', grip: 'hold', harmony: 'peace', hybrid: 'mix', molecular: 'small',
    rage: 'anger', selfish: 'greedy', sergeant: 'official', array: 'row', brutal: 'cruel', citizenship: 'law', civilians: 'people', consensus: 'agreement', distinction: 'honour',
    facial: 'face', implications: 'meaning', innovative: 'new', laughter: 'laugh', monetary: 'money', pose: 'cause', purely: 'only', senator: 'elder', cafe: 'inn', consisting: 'make',
    cult: 'faith', dairy: 'milk', delighted: 'happy', diary: 'book', euro: 'coin', evolved: 'change', invisible: 'hidden', lawsuit: 'case', roster: 'list', slot: 'hole', suspicious: 'doubt',
    teenager: 'child', vacuum: 'empty', allegations: 'ask', anticipate: 'hope', anticipated: 'hope', architect: 'builder', beneficial: 'useful', butler: 'slave', celebrities: 'famous',
    celebrity: 'famous', contractor: 'builder', diameter: 'width', duo: 'pair', enhanced: 'good', fabric: 'cloth', fabulous: 'good', frustrated: 'angry', gambling: 'game', gently: 'soft',
    grief: 'sorrow', inevitable: 'true', lodge: 'house', objectives: 'aim', particles: 'grain', permanently: 'always', separately: 'apart', subtle: 'good', toll: 'tax', tragic: 'sad',
    trainer: 'teacher', unbelievable: 'good', adjust: 'change', allied: 'ally', assess: 'judge', assumption: 'belief', assured: 'true', excellence: 'virtue', hint: 'write', hostile: 'enemy',
    intel: 'word', matrix: 'table', momentum: 'strength', motorcycle: 'cart', nomination: 'choice', obligation: 'work', optical: 'sight', outlook: 'see', prospects: 'hope', scan: 'seek',
    specialized: 'rare', tremendous: 'good', accommodation: 'house', adorable: 'sweet', assure: 'promise', ballot: 'vote', demo: 'show', detect: 'find', detected: 'find', detection: 'seek',
    doll: 'toy', elaborate: 'rich', expertise: 'skill', fiber: 'thread', grocery: 'food', halfway: 'middle', intensive: 'hard', intimate: 'close', martial: 'war', pronounced: 'clear',
    pulse: 'defeat', rational: 'beautiful', specified: 'say', spectacular: 'good', streak: 'line', tolerance: 'patience', accomplish: 'achieve', apology: 'regret', bout: 'fight',
    comeback: 'return', diesel: 'oil', dimensions: 'size', dip: 'sink', effectiveness: 'strength', exceptional: 'rare', hatred: 'hate', limitations: 'border', majesty: 'fame',
    orientation: 'direction', pills: 'medicine', siblings: 'brother', slim: 'thin', someday: 'once', sophisticated: 'clever', stance: 'see', subway: 'road', supportive: 'kind',
    surgical: 'cut', thesis: 'argument', warming: 'warm', airline: 'ship', authentic: 'true', backwards: 'back', bolt: 'nail', bust: 'break', collar: 'neck', cope: 'carry',
    creepy: 'strange', drawings: 'picture', enhance: 'improve', finale: 'finish', induced: 'cause', inspiring: 'noble', intermediate: 'middle', likewise: 'also', lineup: 'row',
    nonetheless: 'still', opposing: 'enemy', placement: 'place', recreation: 'rest', renewed: 'new', elevated: 'high', essence: 'nature', headline: 'title', lobby: 'house', orbit: 'road',
    pork: 'meat', profitable: 'useful', ranch: 'field', reasonably: 'quite', semester: 'word', thereby: 'thus', vampire: 'demon', accommodate: 'hold', accordingly: 'thus',
    aesthetic: 'beauty', badge: 'write', bizarre: 'strange', bounce: 'jump', convenience: 'ease', disappointing: 'sad', equation: 'number', ferry: 'boat', flexibility: 'softness',
    fusion: 'mix', gauge: 'measure', gut: 'belly', inclusion: 'door', innings: 'turn', justified: 'law', mansion: 'house', mega: 'good', palmer: 'pilgrim', peers: 'same', premises: 'house',
    probability: 'chance', slam: 'hit', stakes: 'risk', subscribe: 'join', utter: 'whole', activated: 'begin', barriers: 'wall', buck: 'coin', congrats: 'praise', delicate: 'good',
    disappointment: 'sorrow', evaluate: 'judge', harassment: 'trouble', massage: 'rub', notably: 'especially', precision: 'care', sheer: 'steep', specially: 'especially', stark: 'clear',
    sympathy: 'pity', salmon: 'fish', hardly: 'seldom', disgusting: 'bad', garbage: 'earth', junk: 'earth', keen: 'ready', motivated: 'ready', passionate: 'ready', unfortunate: 'sad',
    // a third pass (31 Oct 2026, morning): the commonest words still unknown, to the nearest meaning the languages have
    flask: 'bottle', immediately: 'soon', slate: 'stone', hillside: 'hill', villager: 'person', loaf: 'piece', navigator: 'sailor', regiment: 'army', importance: 'value', significance: 'value', agrarian: 'agricultural',
    'round-robin': 'league (sport)', format: 'form', berth: 'place', massif: 'mountain', consequently: 'thus', classed: 'call', classified: 'call', indices: 'index', 'city-state': 'state', 'city-states': 'state', populous: 'big', denomination: 'faith', organise: 'order', organize: 'order', characterise: 'show', characterize: 'show',
    // a wave from the wiki's commonest unknown words (31 Oct 2026, afternoon), each to the nearest meaning the languages have
    deploy: 'send', unify: 'join', officiate: 'judge (v)', unveil: 'show', yield: 'give', depict: 'show', annex: 'take', occupy: 'hold', incorporate: 'join',
    spectator: 'crowd', monarch: 'king', monarchy: 'kingdom', panel: 'group', standings: 'rank', personnel: 'worker',
    basin: 'valley', rainfall: 'rain', dispute: 'argument', span: 'cover', compile: 'gather',
    outbreak: 'beginning', warhead: 'weapon', neighbouring: 'near', neighboring: 'near',
    summarise: 'say', summarize: 'say', proclaim: 'say', coastline: 'coast', dissolve: 'finish', reform: 'change', transform: 'change', circulate: 'send', relay: 'send',
    machinery: 'machine', mild: 'soft', dismantle: 'break', colonise: 'conquer', colonize: 'conquer', dune: 'hill', fertile: 'rich',
    medieval: 'old', missile: 'weapon', ore: 'stone', evoke: 'bring', televise: 'show', sporting: 'sport', shrub: 'bush', faction: 'group',
    autonomy: 'freedom', terrain: 'land', dominance: 'power', initiate: 'begin', remainder: 'rest (remainder)', prestigious: 'important',
    hemisphere: 'side', arsenal: 'weapon', motif: 'sign (symbol)', shortlist: 'list', subtropical: 'hot',
    consistent: 'steady', continuous: 'steady', lasting: 'steady', tier: 'step', municipality: 'town', legislature: 'parliament', equivalent: 'same', synonymous: 'same',
    archipelago: 'island', expenditure: 'price', equaliser: 'goal (sport)', strife: 'war', tributary: 'river', challenge: 'problem', compact: 'small',
    protocol: 'law', toponym: 'name', drain: 'flow', amendment: 'change', procedure: 'way (route)', influential: 'important', generate: 'make',
    precipitation: 'rain', warlord: 'lord', prehistoric: 'old',
    strategic: 'important', decisive: 'important', prominent: 'important', concentrate: 'gather', attribute: 'give', classify: 'order (v)', compose: 'make',
    conquest: 'victory', triumph: 'victory', implement: 'make', cautious: 'wise', undergo: 'suffer', prolonged: 'long', extinct: 'dead', remnant: 'rest (remainder)',
    plateau: 'plain', frequent: 'common', workforce: 'worker', modest: 'small', submit: 'give', secretariat: 'council', symbolise: 'show', symbolize: 'show',
    originate: 'come', petroleum: 'oil', rainforest: 'forest', reservoir: 'lake', robust: 'strong', autonomous: 'free', linesman: 'judge', founding: 'beginning',
    reinstate: 'return', lyric: 'word', creation: 'beginning', formation: 'beginning', emergence: 'beginning', adapt: 'change', secede: 'leave', withdraw: 'leave',
    aristocracy: 'noble (adj)', catacomb: 'cave', attract: 'pull', possess: 'have', assign: 'give', cede: 'give', artillery: 'weapon', reliable: 'steady',
    epidemic: 'disease', elevation: 'height', altitude: 'height', scoreline: 'result', championship: 'match', pitch: 'field', duration: 'time', adjacent: 'near',
    motivation: 'reason', renowned: 'famous', barren: 'dry', warfare: 'war', clash: 'battle', dialect: 'language', wildlife: 'animal', wilderness: 'wild', suppress: 'stop', arena: 'stadium', coliseum: 'stadium', replay: 'match', stabilise: 'keep', stabilize: 'keep', trigger: 'cause', uphold: 'keep', encompass: 'contain', highland: 'hill', goldsmith: 'smith', silversmith: 'smith', blacksmith: 'smith', invoke: 'bring', 'semi-finalist': 'team', 'quarter-finalist': 'team', finalist: 'team', permanent: 'steady', cumulative: 'total', dominate: 'rule', steppe: 'plain', audit: 'count', endure: 'suffer', prevail: 'win', headquarters: 'centre', broadcast: 'send', inaugurate: 'open', refurbish: 'repair', rename: 'call', relaunch: 'begin', restore: 'return', constitute: 'make', hub: 'centre', 'sub-continent': 'land', subcontinent: 'land', administer: 'rule', sovereign: 'free', manufacture: 'make', finals: 'match', current: 'modern', absent: 'away', cancel: 'stop', bespoke: 'special', landmass: 'land', jersey: 'shirt', mascot: 'sign (symbol)', emblem: 'sign (symbol)', arable: 'rich', 'kick-off': 'start', 'match-up': 'match', resume: 'continue', arrange: 'order', rail: 'road',
    goalkeeper: 'guard (n)', keeper: 'guard (n)', enlarge: 'grow', widen: 'grow', opt: 'choose', rotate: 'turn', retain: 'keep', restart: 'begin', subside: 'fall', dormant: 'asleep',
    fun: 'joy', program: 'plan (n)', programme: 'plan (n)', author: 'writer', propose: 'suggest', historical: 'old', historic: 'old', ray: 'beam',
    debate: 'argument', mode: 'way (route)', vision: 'sight', estimate: 'guess', affect: 'change', aside: 'away', instance: 'example', reasonable: 'fair',
    bunch: 'group', frequently: 'often', perspective: 'view (opinion)', bible: 'book', cable: 'rope', closely: 'near', constantly: 'always', musical: 'music',
    extensive: 'broad', percentage: 'part', audio: 'sound', fort: 'fortress', comic: 'funny', buddy: 'friend', vacation: 'holiday', narrative: 'story',
    pace: 'step', intention: 'purpose', intent: 'purpose', proven: 'prove', substantial: 'big', considerable: 'big', apparent: 'clear', instrument: 'tool',
    chip: 'bit', domain: 'area', devil: 'demon', regime: 'government', beast: 'animal', celebration: 'festival', cite: 'mention', overseas: 'abroad',
    rely: 'trust', succeed: 'win', dual: 'double', margin: 'border', topics: 'subject', tune: 'song', controversy: 'argument', mutual: 'common',
    arrangement: 'agreement', boundary: 'border', inquiry: 'research', powder: 'dust', vary: 'change', accuracy: 'truth', exclusively: 'only', instantly: 'now',
    magical: 'magic', creature: 'animal', skip: 'jump', security: 'safety', species: 'kind (type)', cent: 'coin', factor: 'cause', relief: 'comfort',
    tip: 'end', debut: 'beginning', introduction: 'beginning', technique: 'method', trend: 'direction', proposal: 'offer (n)', charity: 'gift', pet: 'animal',
    component: 'part', rear: 'back', architecture: 'building', evolution: 'change', inspiration: 'idea', experiment: 'research', researcher: 'scientist',
    alert: 'warn', terror: 'fear (n)', alarm: 'fear (n)', specialist: 'expert', refugee: 'exile', segment: 'part', inspector: 'officer', detective: 'officer',
    signature: 'name', destination: 'end', burden: 'weight', coalition: 'union', federation: 'union', cruise: 'travel', portrait: 'picture',
    negotiations: 'discussion', interpretation: 'explanation', outfit: 'dress', opponent: 'enemy', forward: 'ahead', code: 'law',
    episode: 'part', resource: 'wealth', overall: 'all', interview: 'meeting', concern: 'worry', concerned: 'worried', intend: 'mean', supreme: 'high',
    survey: 'study (n)', combine: 'join', communication: 'speech', appropriate: 'right', approximately: 'almost', millions: 'million',
    appoint: 'choose', resolution: 'decision', academic: 'scholar', opposition: 'enemy', parent: 'father', concert: 'music', somewhat: 'rather',
    absolute: 'whole', constant: 'steady', marine: 'sea', solar: 'sun', fantasy: 'dream', therapy: 'medicine', exact: 'true', expose: 'show',
    valuable: 'precious', visual: 'sight', criticism: 'blame', surrounding: 'near', temporary: 'short', gear: 'tool',
    offensive: 'attack', qualified: 'able', sensitive: 'soft', superior: 'high', transition: 'change', bonus: 'gift', flash: 'light', trail: 'path',
    abandon: 'leave', elite: 'noble', participant: 'member', cleaning: 'clean', increasingly: 'more', incredibly: 'very', suitable: 'proper', desirable: 'good',
    valid: 'true', exhibition: 'show', immigrant: 'stranger', monitor: 'watch', reverse: 'back', comprehensive: 'whole', extraordinary: 'strange',
    epic: 'story', compensation: 'pay', expense: 'cost', infection: 'disease', teen: 'youth', aggressive: 'fierce', suspend: 'stop',
    partly: 'part', collective: 'common', intellectual: 'wise', candy: 'sweet', integrate: 'join', loop: 'ring', remarkable: 'strange',
    mature: 'adult', acceptable: 'good', challenging: 'hard', hilarious: 'funny', quest: 'search', stunning: 'beautiful', encounter: 'meet', exam: 'test',
    examination: 'test', consistently: 'always', diverse: 'different', divine: 'holy', isolated: 'alone', modify: 'change', unexpected: 'sudden', chef: 'cook',
    dominant: 'strong', strict: 'hard', slavery: 'slave', gradually: 'slow', repeatedly: 'again', viewer: 'audience',
    // the wiki's own topics: tournaments, dynasties, thrones
    // the FLLA's own words (the World Cup pages)
    edition: 'time', knockout: 'match', fixture: 'match', playoff: 'match', 'play-off': 'match', venue: 'place', ranking: 'rank', advance: 'go',
    referee: 'judge', confederation: 'union', remaining: 'other', goalscorer: 'player (sport)', scorer: 'player (sport)',
    sign: 'write', cheat: 'betray', deceive: 'betray', host: 'receive', 'semi-final': 'match', semifinal: 'match', quarterfinal: 'match', 'quarter-final': 'match', tournament: 'match', goddess: 'god', nun: 'monk', dynasty: 'family', throne: 'chair', serf: 'slave', guild: 'union',
    // the sky's times (31 Oct 2026)
    collapse: 'fall', mainland: 'land',
    sunset: 'evening', sundown: 'evening', nightfall: 'night', sunrise: 'dawn', daybreak: 'dawn',
    // people
    leader: 'chief', ruler: 'king', boss: 'chief', master: 'lord', servant: 'slave', fellow: 'friend', mate: 'friend', comrade: 'friend', neighbor: 'neighbour',
    folk: 'people', public: 'people', crowd: 'people', citizen: 'person', human: 'person', individual: 'person', adult: 'man (human)', male: 'man (human)',
    female: 'woman', youth: 'child', youngster: 'child', baby: 'child', boy: 'son', girl: 'daughter', papa: 'father', mama: 'mother', granny: 'grandmother',
    husband: 'husband', wife: 'wife', bride: 'wife', groom: 'husband', fiance: 'husband', spouse: 'husband',
    // the world
    earth: 'earth', globe: 'world', planet: 'world', area: 'place', region: 'land', zone: 'place', spot: 'place', site: 'place', location: 'place',
    position: 'place', ground: 'earth', soil: 'earth', dirt: 'earth', rock: 'stone', pebble: 'stone', hill: 'hill', peak: 'mountain', summit: 'mountain',
    stream: 'river', creek: 'river', brook: 'river', pond: 'lake', pool: 'lake', coast: 'shore', beach: 'shore', bank: 'shore', woods: 'forest', wood: 'tree',
    storm: 'storm', breeze: 'wind', sky: 'sky', heaven: 'sky', light: 'light', sunshine: 'sun', moonlight: 'moon', darkness: 'dark',
    // time
    period: 'time', moment: 'time', occasion: 'time', instant: 'time', season: 'time',
    tonight: 'tonight', dusk: 'evening', dawn: 'morning', noon: 'day', midday: 'day', midnight: 'night', weekend: 'week', future: 'tomorrow',
    // things
    stuff: 'thing', object: 'thing', item: 'thing', matter: 'thing', affair: 'thing', business: 'work', job: 'work', labour: 'work', labor: 'work', task: 'work', duty: 'work',
    service: 'work', career: 'work', employment: 'work', effort: 'work', toil: 'work', path: 'road', street: 'road', route: 'road', track: 'road', lane: 'road', way: 'road',
    gift: 'gift', present: 'gift', price: 'price', cost: 'price', fee: 'price', wages: 'money', salary: 'money', funds: 'money', fund: 'money', cash: 'money', wealth: 'wealth',
    rule: 'law', rules: 'law', order: 'law', justice: 'law', right: 'law', rights: 'law', power: 'strength', force: 'strength', energy: 'strength',
    tale: 'story', myth: 'story', legend: 'story', news: 'word', message: 'word', report: 'word', speech: 'word', language: 'language', tongue: 'language',
    book: 'book', letter: 'letter', paper: 'paper', page: 'paper', note: 'letter', mark: 'sign', symbol: 'sign', signal: 'sign',
    building: 'house', home: 'home', hut: 'house', hall: 'house', palace: 'house', room: 'room', chamber: 'room', door: 'door', gate: 'door', entrance: 'door',
    meal: 'meal', supper: 'meal', feast: 'feast', drink: 'drink', beverage: 'drink', clothing: 'clothes', clothes: 'clothes', garment: 'clothes', dress: 'clothes',
    vessel: 'ship', boat: 'boat', ship: 'ship', cart: 'cart', wagon: 'cart', carriage: 'cart',
    // qualities
    huge: 'big', vast: 'big', enormous: 'big', giant: 'big', grand: 'big', massive: 'big', mighty: 'strong', powerful: 'strong', tough: 'strong',
    tiny: 'small', minor: 'small', slight: 'small', petty: 'small', ancient: 'old', aged: 'old', elderly: 'old', former: 'old', modern: 'new', fresh: 'new', recent: 'new', latest: 'new',
    correct: 'true', real: 'true', actual: 'true', genuine: 'true', accurate: 'true', false: 'false', fake: 'false', wrong: 'bad', evil: 'bad', wicked: 'bad', poor: 'poor',
    excellent: 'good', great: 'good', wonderful: 'good', fine: 'good', okay: 'good', ok: 'good', perfect: 'good', best: 'good', better: 'good', worse: 'bad', worst: 'bad',
    awesome: 'good', amazing: 'good', brilliant: 'good', pleasant: 'good', kindly: 'kind', gentle: 'kind', generous: 'kind', fierce: 'angry', furious: 'angry', mad: 'angry',
    afraid: 'afraid', scared: 'afraid', frightened: 'afraid', fearful: 'afraid', brave: 'brave', bold: 'brave', courageous: 'brave', calm: 'quiet', silent: 'quiet', loud: 'loud',
    easy: 'easy', simple: 'easy', difficult: 'hard', hard: 'hard', sure: 'true', certain: 'true', clear: 'clear', obvious: 'clear', plain: 'clear',
    main: 'first', primary: 'main', principal: 'main', final: 'last', ultimate: 'last', single: 'one', sole: 'one', lone: 'alone', lonely: 'alone',
    entire: 'whole', complete: 'whole', total: 'whole', full: 'full', empty: 'empty', bare: 'empty', healthy: 'healthy', sick: 'sick', ill: 'sick', unwell: 'sick',
    ready: 'ready', able: 'can', likely: 'perhaps', various: 'many', several: 'some', numerous: 'many', countless: 'many', multiple: 'many', plenty: 'many', lots: 'many', lot: 'many',
    common: 'common', usual: 'common', normal: 'common', ordinary: 'common', regular: 'common', typical: 'common', rare: 'rare', special: 'rare', unique: 'rare', strange: 'strange', weird: 'strange', odd: 'strange',
    similar: 'same', equal: 'same', identical: 'same', different: 'other', separate: 'other', distinct: 'other', foreign: 'foreign', alien: 'foreign', native: 'local', personal: 'own', private: 'own',
    important: 'big', serious: 'heavy', grave: 'heavy', glad: 'happy', pleased: 'happy', cheerful: 'happy', merry: 'happy', sorry: 'sad', upset: 'sad', miserable: 'sad',
    dear: 'dear', darling: 'dear', beloved: 'dear', cute: 'beautiful', fair: 'beautiful', ugly: 'ugly', nasty: 'bad', dirty: 'dirty', filthy: 'dirty', clean: 'clean', pure: 'clean',
    // doing
    permit: 'allow', let: 'allow', start: 'begin', commence: 'begin', continue: 'continue', proceed: 'go', finish: 'finish', end: 'finish', stop: 'stop', cease: 'stop', quit: 'stop',
    happen: 'happen', occur: 'happen', receive: 'take', obtain: 'take', gain: 'take', acquire: 'take', earn: 'take', get: 'take', fetch: 'bring', deliver: 'bring', provide: 'give', supply: 'give', offer: 'give', grant: 'give', donate: 'give',
    attempt: 'try', seek: 'seek', search: 'seek', hunt: 'hunt', locate: 'find', discover: 'find', notice: 'see', observe: 'see', view: 'see', witness: 'see', recognise: 'know', recognize: 'know', realise: 'know', realize: 'know', understand: 'understand',
    suppose: 'think', guess: 'think', consider: 'think', imagine: 'think', expect: 'hope', reckon: 'think', believe: 'believe', trust: 'trust', doubt: 'doubt',
    reply: 'answer', respond: 'answer', inform: 'tell', explain: 'tell', describe: 'tell', mention: 'say', declare: 'say', announce: 'say', claim: 'say', shout: 'shout', cry: 'weep', sob: 'weep', scream: 'shout',
    travel: 'travel', journey: 'travel', wander: 'walk', march: 'walk', hurry: 'run', rush: 'run', race: 'run', chase: 'follow', pursue: 'follow', depart: 'leave', exit: 'leave', escape: 'flee', arrive: 'arrive', reach: 'arrive', enter: 'enter',
    rise: 'rise', climb: 'climb', descend: 'fall', drop: 'fall', sink: 'sink', lift: 'lift', raise: 'lift', carry: 'carry', bear: 'carry', haul: 'pull', drag: 'pull', push: 'push', press: 'push',
    construct: 'build', erect: 'build', produce: 'make', form: 'make', craft: 'make', shape: 'make', prepare: 'make', fix: 'repair', mend: 'repair', destroy: 'break', ruin: 'break', smash: 'break', damage: 'break', harm: 'hurt', injure: 'hurt', wound: 'hurt',
    battle: 'fight', combat: 'fight', attack: 'attack', defend: 'defend', protect: 'defend', guard: 'guard', save: 'save', rescue: 'save', murder: 'kill', slay: 'kill',
    purchase: 'buy', trade: 'trade', sell: 'sell', spend: 'pay', owe: 'owe', lend: 'lend', borrow: 'borrow', steal: 'steal', rob: 'steal',
    wish: 'want', desire: 'want', need: 'need', require: 'need', like: 'like', enjoy: 'like', adore: 'love', hate: 'hate', despise: 'hate', fear: 'fear', dread: 'fear', worry: 'fear',
    rest: 'rest', relax: 'rest', nap: 'sleep', dream: 'dream', wake: 'wake', awake: 'wake', dine: 'eat', feed: 'feed', consume: 'eat',
    talk: 'speak', chat: 'speak', discuss: 'speak', converse: 'speak', argue: 'argue', quarrel: 'argue', agree: 'agree', refuse: 'refuse', deny: 'refuse', reject: 'refuse', accept: 'take',
    command: 'command', instruct: 'teach', educate: 'teach', train: 'teach', study: 'learn', practise: 'learn', practice: 'learn', remember: 'remember', recall: 'remember', forget: 'forget',
    keep: 'keep', hold: 'hold', grab: 'take', seize: 'take', grasp: 'hold', catch: 'catch', throw: 'throw', toss: 'throw', hurl: 'throw', cast: 'throw', shoot: 'shoot',
    stay: 'stay', remain: 'stay', wait: 'wait', await: 'wait', dwell: 'live', reside: 'live', inhabit: 'live', settle: 'live',
    grow: 'grow', develop: 'grow', increase: 'grow', expand: 'grow', spread: 'spread', shrink: 'reduce', decrease: 'reduce', reduce: 'reduce', lose: 'lose', win: 'win', defeat: 'defeat', beat: 'defeat',
    change: 'change', alter: 'change', turn: 'turn', move: 'move', shift: 'move', open: 'open', close: 'close', shut: 'close', lock: 'close',
    show: 'show', display: 'show', reveal: 'show', hide: 'hide', conceal: 'hide', cover: 'cover', wrap: 'cover', wear: 'wear',
    write: 'write', record: 'write', print: 'write', draw: 'pull', paint: 'paint', sing: 'sing', dance: 'dance', play: 'play', laugh: 'laugh', smile: 'smile',
    pray: 'pray', worship: 'pray', bless: 'bless', curse: 'curse', marry: 'marry', wed: 'marry', bury: 'bury', mourn: 'weep',
    use: 'use', employ: 'use', apply: 'use', serve: 'serve', obey: 'obey', govern: 'rule', reign: 'rule', lead: 'lead', guide: 'lead', direct: 'lead', manage: 'lead', control: 'rule',
    help: 'help', aid: 'help', assist: 'help', support: 'help', join: 'join', unite: 'join', gather: 'gather', collect: 'gather', meet: 'meet', visit: 'visit', welcome: 'greet', greet: 'greet',
    send: 'send', post: 'send', mail: 'send', call: 'call', name: 'name', ask: 'ask', question: 'ask', beg: 'ask', request: 'ask', demand: 'ask', invite: 'call',
    yearn: 'miss',
    // the long tail of the commonest 4,000 (wordfreq), each to the nearest meaning the lexicon has; Earth's modern things to the
    // modern words (lexicon/modern.js)
    phone: 'telephone', phones: 'telephone', mobile: 'mobile phone', tv: 'television', movie: 'cinema', movies: 'cinema', film: 'cinema', films: 'cinema',
    plane: 'aeroplane', airplane: 'aeroplane', aircraft: 'aeroplane', truck: 'car', vehicle: 'cart', bike: 'bicycle', auto: 'car', web: 'internet', online: 'internet',
    media: 'newspaper', journal: 'newspaper', magazine: 'magazine', network: 'net', data: 'knowledge', info: 'information', tech: 'science',
    college: 'university', academy: 'school', committee: 'council', congress: 'assembly', senate: 'council', parliament: 'parliament', cabinet: 'council', commission: 'council',
    officer: 'official', staff: 'worker', employee: 'worker', employees: 'worker', crew: 'troop', squad: 'team', band: 'group', gang: 'group', firm: 'company (business)',
    corporation: 'company (business)', enterprise: 'company (business)', agency: 'office (post)', bureau: 'office (post)', store: 'shop', retail: 'sell',
    commerce: 'trade', currency: 'money', revenue: 'profit', savings: 'wealth', luxury: 'wealth', assets: 'property', possession: 'property',
    course: 'way (route)', class: 'kind (type)', sort: 'kind (type)', variety: 'kind (type)', style: 'method', manner: 'method',
    behaviour: 'custom', behavior: 'custom', routine: 'custom', habit: 'habit', act: 'work', action: 'work', actions: 'work', activity: 'work', activities: 'work', operation: 'work',
    event: 'thing', incident: 'thing', series: 'line', term: 'word', statement: 'word', text: 'word', script: 'word', document: 'paper', documents: 'paper', ticket: 'paper', file: 'paper',
    board: 'beam', model: 'picture', figure: 'shape', pattern: 'shape', version: 'form (shape)', copy: 'picture', photo: 'picture', photos: 'picture', image: 'picture', chart: 'map',
    stage: 'step', phase: 'step', step: 'step', access: 'way (route)', entry: 'door', district: 'quarter (town)', neighbourhood: 'quarter (town)', neighborhood: 'quarter (town)', county: 'province',
    response: 'answer', reaction: 'answer', solution: 'answer', standard: 'law', legislation: 'law', principle: 'law',
    association: 'union', alliance: 'union', conference: 'meeting', convention: 'meeting', session: 'meeting', residents: 'people', resident: 'people', audience: 'crowd',
    pressure: 'force', violence: 'force', capacity: 'strength', content: 'thing', credit: 'loan', focus: 'attention', section: 'part', portion: 'part', division: 'part', unit: 'part', sector: 'part',
    element: 'part', elements: 'part', chapter: 'part', degree: 'level', grade: 'rank', status: 'rank', contact: 'touch', tour: 'journey', trip: 'journey', adventure: 'journey',
    flight: 'journey', scene: 'picture', opportunity: 'chance', features: 'sign', brand: 'sign', label: 'sign', defense: 'defend',
    stock: 'goods', impact: 'effect', outcome: 'result', consequence: 'result', consequences: 'result', lack: 'need (n)', organisation: 'group', organization: 'group', institution: 'group',
    address: 'place', analysis: 'study (n)', contest: 'fight', professor: 'teacher', advice: 'opinion', award: 'gift', prize: 'gift', reward: 'gift', block: 'stone',
    equipment: 'tool', device: 'tool', theory: 'idea', concept: 'idea', notion: 'idea', cell: 'room', bedroom: 'room', apartment: 'house', housing: 'house', drug: 'medicine', drugs: 'medicine',
    environment: 'nature', executive: 'chief', mayor: 'chief', chairman: 'chief', director: 'chief', manager: 'chief', commander: 'general (n)', colonel: 'general (n)', application: 'use (n)',
    function: 'use (n)', source: 'spring', origin: 'beginning', facility: 'building', facilities: 'building', target: 'aim', goal: 'aim', agent: 'servant', basis: 'ground',
    foundation: 'ground', option: 'choice', alternative: 'choice', influence: 'power (rule)', leadership: 'power (rule)', progress: 'increase', length: 'distance', balance: 'scales (weighing)',
    connection: 'tie', bond: 'tie', criminal: 'thief', farm: 'field', investigation: 'search', responsibility: 'duty', religion: 'faith', strategy: 'plan (n)', scheme: 'plan (n)',
    plot: 'plan (n)', core: 'heart', description: 'story', assistant: 'servant', emergency: 'danger', threat: 'danger', accident: 'trouble', disaster: 'trouble', intelligence: 'wisdom',
    limit: 'border', proof: 'sign', suit: 'clothes', lawyer: 'judge', attorney: 'judge', exercise: 'work', appeal: 'ask', drama: 'play', relations: 'friendship', relationship: 'friendship',
    studio: 'workshop', actor: 'player', confidence: 'faith', identity: 'name', struggle: 'fight', fault: 'mistake', error: 'mistake', talent: 'skill',
    temperature: 'heat', jail: 'prison', literature: 'book', theme: 'subject', alcohol: 'liquor', cycle: 'wheel', entertainment: 'game', universe: 'world', attitude: 'opinion',
    definition: 'meaning', liberty: 'freedom', load: 'weight', diet: 'food', navy: 'fleet', pleasure: 'joy', storage: 'storehouse', expert: 'master', grace: 'mercy',
    client: 'customer', clients: 'customer', sample: 'example', license: 'permission', consent: 'permission', pilot: 'driver', theatre: 'play', theater: 'play',
    childhood: 'youth', comedy: 'joke', engineer: 'craftsman', highway: 'road', avenue: 'road', jury: 'council', monster: 'demon', philosophy: 'wisdom', tone: 'sound', pocket: 'bag',
    gap: 'hole', atmosphere: 'air', anxiety: 'fear (n)', horror: 'fear (n)', angel: 'spirit', duke: 'lord', penalty: 'punishment', assault: 'attack', fiction: 'story', desk: 'table',
    output: 'product', welfare: 'health', wire: 'rope', deck: 'floor', dragon: 'snake', conclusion: 'end', crystal: 'jewel', idiot: 'fool', lifetime: 'life', medal: 'coin',
    bishop: 'priest', pope: 'priest', forum: 'square (town)', journalist: 'writer', fraud: 'lie (untruth)', legacy: 'inheritance', heritage: 'inheritance',
    glory: 'fame', landscape: 'land', logic: 'reason', ambassador: 'envoy', poll: 'vote (n)', sequence: 'order (arrangement)', column: 'pillar', sum: 'total', emotions: 'heart', emotion: 'heart',
    // qualities and the rest
    average: 'common', original: 'old', initial: 'first', prime: 'main', cool: 'cold', professional: 'able',
    specific: 'special', particular: 'special', limited: 'small', potential: 'possible', positive: 'good', negative: 'bad', previous: 'former', prior: 'former', extra: 'more', additional: 'more',
    active: 'busy', commercial: 'trade', basic: 'simple', complex: 'difficult', complicated: 'difficult',
    critical: 'serious', severe: 'serious', extreme: 'serious', essential: 'necessary', vital: 'necessary', crucial: 'necessary', relevant: 'important', significant: 'important', major: 'important',
    senior: 'old', junior: 'young', civil: 'public', domestic: 'local', internal: 'inner', external: 'outer', religious: 'holy', spiritual: 'holy', sacred: 'holy',
    crazy: 'foolish', insane: 'foolish', silly: 'foolish', dumb: 'foolish', ridiculous: 'foolish', fantastic: 'excellent', incredible: 'excellent', outstanding: 'excellent', impressive: 'excellent',
    horrible: 'terrible', scary: 'terrible', violent: 'cruel', guilty: 'bad', innocent: 'clean', unknown: 'strange', unusual: 'strange', random: 'strange', curious: 'strange',
    comfortable: 'pleasant', delicious: 'sweet', attractive: 'beautiful', romantic: 'beautiful', exciting: 'interesting', interested: 'interesting', annoying: 'boring', tall: 'high', broad: 'wide',
    brief: 'short', immediate: 'near', willing: 'ready', careful: 'wise', capable: 'able', unable: 'weak',
    grateful: 'glad', excited: 'glad', disappointed: 'sad', confident: 'brave', moral: 'good', decent: 'good', visible: 'clear',
    nearby: 'near', remote: 'far', upcoming: 'next', subsequent: 'next', latter: 'last', alright: 'good',
    // doing
    add: 'join', added: 'join', adding: 'join', designed: 'make', design: 'make', create: 'make', created: 'make', established: 'build', establish: 'build', founded: 'build',
    remove: 'take', removed: 'take', charge: 'ask', charged: 'ask', project: 'plan', review: 'test', identify: 'recognise', determine: 'decide', confirm: 'agree', approve: 'agree',
    ensure: 'make', maintain: 'keep', secure: 'protect', switch: 'change', transfer: 'move', transport: 'carry', launch: 'begin', introduce: 'bring', recommend: 'advise', encourage: 'help',
    promote: 'help', participate: 'join', contribute: 'give', reflect: 'think', remind: 'warn', indicate: 'show', refer: 'mention', regard: 'think', tend: 'care',
    arrest: 'imprison', ban: 'forbid', crash: 'fall', strike: 'hit', solve: 'answer', operate: 'work', perform: 'do', conduct: 'lead', engage: 'join', extend: 'grow', stretch: 'pull',
    repeat: 'say', quote: 'say', swear: 'promise', suspect: 'doubt', register: 'write', update: 'change', download: 'take', click: 'push', pack: 'gather', reserve: 'keep', recover: 'heal',
    bother: 'trouble', appreciate: 'thank', excuse: 'forgive', favor: 'help', favour: 'help', abuse: 'hurt', capture: 'catch', captured: 'catch', delay: 'wait',
    dismiss: 'refuse', secretary: 'clerk', tied: 'level', disciplinary: 'hard', refereeing: 'referee', trio: 'group', pairing: 'pair', fishing: 'fish',
    marketing: 'trade (n)', stitch: 'sew', undertake: 'do', recycle: 'use', hike: 'walk', precise: 'true', uneasy: 'hard', exhausted: 'tired', demoralised: 'sad', demoralized: 'sad', periphery: 'edge', herder: 'shepherd', utilise: 'use', utilize: 'use', stunt: 'stop', treasury: 'storehouse', mobilise: 'gather', mobilize: 'gather',
    alternate: 'change', harvesting: 'harvest', tension: 'trouble', privatisation: 'sale', privatization: 'sale', intersection: 'meeting', banking: 'bank (money)', discharge: 'flow', curtail: 'reduce', plunge: 'throw', exploit: 'use', aluminum: 'aluminium', assemble: 'gather', entrant: 'member', draft: 'write', urbanised: 'urban', urbanized: 'urban', prefecture: 'province', assert: 'hold', preserve: 'keep',
    boost: 'lift', associate: 'join', connect: 'join', link: 'join', mount: 'climb', retire: 'rest', graduate: 'finish', schedule: 'plan', guarantee: 'promise',
    // the third wave's neighbours (31 Oct 2026): the wiki's words read as its new concepts or the nearest older ones
    allocation: 'distribution', provision: 'supply', anthropomorphic: 'human', sponsorship: 'sponsor', destruction: 'ruin', endorsement: 'agreement',
    consultation: 'discussion', regulatory: 'official (adj)', geographic: 'geographical', entity: 'thing', retrospectively: 'later', participation: 'presence', stockpile: 'storehouse',
    exceed: 'pass (by)', surpass: 'pass (by)', industrialisation: 'industry', methodology: 'method', parity: 'equality', interior: 'middle', culminate: 'finish',
    dissolution: 'end', medium: 'middle', partition: 'divide', decolonisation: 'independence', constituent: 'part', detonation: 'explosion', tally: 'total', reunification: 'union',
    submission: 'offer (n)', additionally: 'also', silhouette: 'shadow', unchanged: 'same', comparatively: 'rather', falcon: 'hawk', exodus: 'migration', minimal: 'small',
    variation: 'difference', civilisation: 'culture', median: 'middle', startup: 'company (business)', perceive: 'see', bulk: 'mass', bentonite: 'clay', bracket: 'group',
    renovation: 'repair', maximise: 'increase', showcase: 'show', inauguration: 'beginning', electronic: 'electronics', acknowledge: 'admit', stagnation: 'decline', facilitate: 'help',
    revolt: 'rebellion', arguably: 'perhaps', wadi: 'valley', expanse: 'area', junta: 'council', dependency: 'territory', geopolitical: 'political', secession: 'independence',
    nationalistic: 'nationalist', flourish: 'grow', turmoil: 'unrest', bauxite: 'mineral', gypsum: 'mineral', reinsurance: 'insurance', advertising: 'advertisement', guideline: 'law',
    icon: 'image', practically: 'almost', reliant: 'dependent', taxation: 'tax', calculate: 'count', highlight: 'show', supercontinent: 'continent', malnutrition: 'hunger', bloc: 'union',
    flora: 'vegetation', fauna: 'animal', bismuth: 'metal', manganese: 'metal', lithium: 'metal', nickel: 'metal', palladium: 'metal', reduction: 'decline', foremost: 'first',
    integral: 'necessary', construction: 'building', reconstruction: 'building', contender: 'rival', interruption: 'break', resort: 'town', aggregate: 'total',
    precedent: 'example', durable: 'strong', riverine: 'river', longlist: 'list', nominee: 'candidate', candidacy: 'bid', acclaim: 'fame', waterway: 'river', crest: 'sign (symbol)',
    socioeconomic: 'economic', multiparty: 'free', emigrate: 'leave', distant: 'far', ephemeral: 'short', hyperarid: 'arid', ecoregion: 'region', immense: 'big', battleground: 'battlefield',
    marshland: 'marsh', breakdown: 'failure', neglect: 'forget', lesser: 'small', topography: 'land', violation: 'crime', biodiverse: 'rich', hegemony: 'power (rule)', epicentre: 'centre',
    vault: 'roof', cityscape: 'city', prefect: 'governor', savoury: 'salty', habitation: 'home', escalate: 'grow', monopolise: 'hold', convergence: 'meeting', sprawl: 'spread',
    humanitarian: 'kind', maintenance: 'care', supervision: 'care', outlying: 'far', dynastic: 'royal', sporadic: 'rare', multilateral: 'international', autocratic: 'authoritarian',
    modernisation: 'innovation', devastating: 'terrible', purge: 'massacre', advocate: 'support', demonstration: 'protest (n)', prosecute: 'judge (v)', unmarried: 'single', tertiary: 'third',
    uninterrupted: 'whole', accord: 'agreement', involvement: 'part', redenomination: 'change', turnover: 'income', silica: 'sand', fiscal: 'financial', wartime: 'war', peacetime: 'peace',
    economist: 'scholar', levy: 'tax', fintech: 'finance', nationwide: 'national', initiative: 'plan (n)', lodging: 'inn', sightseeing: 'tourism', townhouse: 'house', background: 'past',
    imperialism: 'empire', liberation: 'freedom', backbone: 'spine', discourse: 'speech', ceasefire: 'armistice', pluralistic: 'free', multilingual: 'bilingual', destitute: 'poor',
    megadiverse: 'rich', hotspot: 'centre', expedition: 'journey', displacement: 'migration', abolition: 'end', outpost: 'camp', plentiful: 'abundant', foothill: 'hill', subjugate: 'conquer',
    thermal: 'warm', holdings: 'property', fluctuate: 'change', sodium: 'salt', statistics: 'statistic', silicate: 'stone', unintelligible: 'strange', analyst: 'scholar', infamous: 'famous',
    notorious: 'famous', rampant: 'widespread', bureaucratic: 'administrative', riverbed: 'river', comparative: 'comparable', prominence: 'fame', suffrage: 'vote (n)', shrubland: 'bush',
    biome: 'region', mayoralty: 'mayor', catastrophic: 'terrible', resistance: 'defence', archaeological: 'ancient', consolidate: 'join', affiliate: 'join', accede: 'join',
    midfielder: 'player (sport)', striker: 'player (sport)', winger: 'player (sport)', incarcerate: 'imprison', behead: 'kill', demolish: 'destroy', surge: 'rise', excavate: 'dig', decimate: 'destroy', crackdown: 'attack', laud: 'praise', privatise: 'sell', resign: 'leave',
});

/**
 * English suffixes read back to the base and the language's own derivation
 * (lexicon/derivation.js DERIVATIONS): which affix, from what part of
 * speech, and the base spellings to try (lead-er, writ-er from write,
 * happi-ness from happy, gold-en).
 */
export const SUFFIXES = [
    { re: /(?:er|or|ar)$/, affix: 'AGENT', from: 'v', to: 'n', bases: (s) => [s, `${s}e`, s.replace(/(.)\1$/, '$1'), s.replace(/i$/, 'y')] },
    { re: /ist$/, affix: 'AGENT', from: 'v', to: 'n', bases: (s) => [s, `${s}e`] },
    { re: /(?:ness|ity|ty)$/, affix: 'ABSTRACT', from: 'adj', to: 'n', bases: (s) => [s, s.replace(/i$/, 'y'), `${s}e`, s.replace(/il$/, 'le')] },
    { re: /(?:ment|ion|ation|ition|ance|ence|al|age)$/, affix: 'ABSTRACT', from: 'v', to: 'n', bases: (s) => [s, `${s}e`, `${s}ate`, s.replace(/at$/, ''), s.replace(/s$/, 'd'), s.replace(/(.)\1$/, '$1')] },
    { re: /(?:en|al|ic|ical|ous|ful|ish|ern|ary|ive|ian)$/, affix: 'ADJZ', from: 'n', to: 'adj', bases: (s) => [s, `${s}e`, `${s}y`, s.replace(/(.)\1$/, '$1'), s.replace(/i$/, 'y'), s.replace(/at$/, 'e'), s.replace(/iv$/, 'e')] },
    // rainy, windy, rocky, sunny: the weather and the ground, where English makes most of them
    { re: /y$/, affix: 'ADJZ', from: 'n', to: 'adj', bases: (s) => [s, s.replace(/(.)\1$/, '$1'), `${s}e`], minStem: 3 },
    { re: /less$/, affix: 'PRIV', from: 'n', to: 'adj', bases: (s) => [s, s.replace(/i$/, 'y')] },
    { re: /(?:let|ling|ette)$/, affix: 'DIM', from: 'n', to: 'n', bases: (s) => [s] },
];

/** Qualities English says with a verb's word, where the languages have a quality of their own: "the mean age" (the common one), "live commentary". */
export const ADJ_SENSES = dict({ individual: 'single', mean: 'common', live: 'alive', overall: 'whole', sole: 'single', direct: 'straight', average: 'common' });
/** Nouns English makes of its verbs, where the languages have a noun of their own: "a 3–2 win", a victory. */
export const NOUN_SENSES = dict({ row: 'line', plant: 'herb', reserve: 'supply', score: 'result', preserve: 'park', transport: 'journey', upset: 'surprise', win: 'victory', record: 'result', control: 'power', tie: 'match', average: 'middle', round: 'part', change: 'difference', mean: 'middle', figure: 'number', means: 'way' });

/**
 * Verbs English makes of nouns whose synonym above is a noun ("award": a gift;
 * "awarded": given): the verb each is said with, where the word is a verb.
 */
export const VERB_SENSES = dict({
    // (a light that shines or glows burns, the nearest the languages have: "the lights of the harbour burn on the water")
    shine: 'burn', glow: 'burn', gleam: 'burn',
    // ("styled as the Ayuman Continental Tournament": called so; "has experienced stable growth": has seen it)
    style: 'call', experience: 'see', frame: 'show', store: 'keep', fragment: 'break', block: 'close',
    // (the wiki's commonest verbs after "was" with no meaning of their own, 1 Nov 2026: "was expelled from", "were issued", "was crowned")
    repay: 'pay', roof: 'cover', depopulate: 'empty', expel: 'throw', derive: 'take', exclude: 'leave', accompany: 'follow', confer: 'give', distribute: 'divide', install: 'put', deem: 'think', assassinate: 'kill', halt: 'stop',
    issue: 'give', honour: 'praise', honor: 'praise', crown: 'make', brand: 'call', rebrand: 'call', situate: 'find', supersede: 'replace',
    claim: 'take', defeat: 'win', beat: 'win', concede: 'give', score: 'make', hold: 'hold', stage: 'hold', separate: 'divide', state: 'say', average: 'make', place: 'put', list: 'write', captain: 'lead', rank: 'order', name: 'call', dress: 'wear',
    award: 'give', present: 'give', allocate: 'give', grant: 'give', emerge: 'appear', commission: 'order', border: 'touch', base: 'build', involve: 'join',
    feature: 'show', mark: 'show', title: 'call', field: 'send', top: 'lead', head: 'lead', house: 'hold', land: 'arrive', ship: 'send', permit: 'allow',
    mine: 'dig', sack: 'drive', decline: 'fall', bomb: 'attack', massacre: 'kill', dispute: 'argue',
    // (everyday verbs the lexicon has no root for, by the nearest it has, 22 Dec 2026)
    free: 'release', clean: 'wash', rust: 'rot', melt: 'thaw', leak: 'drip', preach: 'teach', repent: 'regret', invent: 'discover', rebel: 'protest', bark: 'shout', postpone: 'move',
    merge: 'join', inherit: 'receive', cluster: 'gather', disintegrate: 'break', seed: 'order',
});
