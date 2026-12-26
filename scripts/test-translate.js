/**
 * The translator reads ordinary English whole (30 Oct 2026: "Forty people
 * came to the wedding" lost "forty" and "came", and "sailed" went
 * untranslated, once the wider vocabulary gave "sail" a noun and a verb).
 * Fifteen sentences, from the everyday to DJ's own species, translated in
 * twelve languages of every family on the chart; every word must arrive.
 *
 *   node scripts/test-translate.js
 */
import { stateInWorld } from './world.js';
import { translate } from '../js/engine/text/translate.js';

const SENTENCES = ['The old man saw a white bird on the stone.', 'My mother gives bread to the children.', 'We will go to the city tomorrow.', 'The king does not trust the merchant.',
    'Two horses drink water from the river.', 'The priest prays in the temple at night.', 'She bought salt and oil at the market.', 'The soldiers burned the village in the war.',
    'I remember the song of my grandmother.', 'The ship sailed across the sea to the island.', 'The Farl sleeps by the fire.', 'They harvest Vasis in the autumn.',
    'The wind is cold in winter.', 'Forty people came to the wedding.', 'The child is afraid of the dark forest.'];
const LANGS = ['emaran', 'lycroan', 'ealdorii', 'estijan', 'standard-dahen', 'passonin', 'casan', 'sakernlesi', 'arten', 'suenan', 'seljan', 'trian'];
let passed = 0, failed = 0;
console.log('── The translator reads ordinary English whole ──');
for (const id of LANGS) {
    const st = stateInWorld(id, 1765);
    const lost = [];
    for (const s of SENTENCES) {
        let r;
        try { r = translate(st, s); } catch (e) { lost.push(`${s} (${e.message})`); continue; }
        for (const m of r.missing || []) lost.push(`${m} in "${s}"`);
        for (const sen of r.sentences) for (const w of sen.words || []) if (w.missing) lost.push(`${w.gloss} in "${s}"`);
    }
    if (lost.length) { failed++; console.log(`  FAIL ${id}: ${lost.slice(0, 5).join('; ')}`); } else passed++;
}
// ── The longer texts and the English the full-size translator reads (31 Oct 2026) ──
console.log('── Longer texts, and everyday English, arrive whole ──');
{
    const { TEXTS, fillText } = await import('../js/engine/text/texts.js');
    const { analyseEnglish } = await import('../js/engine/text/translate.js');
    const EVERYDAY = ['Long ago a poor man lived near the forest.', 'One day he went into the forest.', 'There is a house in the forest.', 'Three days ago the king died.',
        'The man let the bird go.', 'Work together, and the land will be rich.', 'My dear mother, I am well.', 'They work in the fields every day.',
        'She sings well, and he walked quickly.', 'The leaders gathered in the golden hall.', 'Everyone was afraid, but nobody left.', 'Maybe the government will help the community.',
        'The older brother is bigger than the youngest sister.', 'Every family will have land and water.', 'You could help me with this problem.'];
    for (const id of ['ukhdari', 'standard-dahen', 'arten']) {
        const st = stateInWorld(id, 1765);
        const lost = [];
        const texts = TEXTS.flatMap((t) => { const f = fillText(t, { country: 'Ukhdari', city: 'Borshavi' }); return [f.title, ...f.paragraphs]; });
        // and the phrasebook (js/engine/text/phrasebook.js)
        const { PHRASEBOOK } = await import('../js/engine/text/phrasebook.js');
        const phrases = PHRASEBOOK.flatMap((sec) => sec.phrases.map((p) => p.replace('{country}', 'Ukhdari').replace('{city}', 'Borshavi')));
        for (const s of [...texts, ...EVERYDAY, ...phrases]) {
            let r;
            try { r = translate(st, s); } catch (e) { lost.push(`${s} (${e.message})`); continue; }
            for (const m of r.missing || []) lost.push(`${m} in "${s}"`);
        }
        if (lost.length) { failed++; console.log(`  FAIL ${id}: ${lost.slice(0, 6).join('; ')}`); } else passed++;
    }
    // the analyser's readings that went wrong before (31 Oct 2026)
    const clauses = (s) => analyseEnglish(s).sentences[0].clauses;
    const check = (name, cond) => { if (cond) passed++; else { failed++; console.log(`  FAIL ${name}`); } };
    check('"land and water" is two things, not "water" a command', clauses('Every family will have land and water.').length === 1 && clauses('Every family will have land and water.')[0].object?.and?.head === 'water');
    check('"salt and oil" stays two things', clauses('She bought salt and oil at the market.').length === 1);
    check('"I eat meat and drink water" is two verbs', clauses('I eat meat and drink water.').length === 2);
    check('"will have land" keeps "have" in the future', clauses('Every family will have land and water.')[0].verb === 'have' && clauses('Every family will have land and water.')[0].tense === 'FUT');
    check('"could" is "can" in the past', clauses('You could help me.')[0].modal === 'can' && clauses('You could help me.')[0].tense === 'PST');
    check('"three days ago" is before three days', clauses('Three days ago the king died.')[0].obliques.some((o) => o.prep === 'before'));
    check('"let the bird go" has its second verb', clauses('The man let the bird go.')[0].complement === 'go');

    // ── Relative clauses, what is said, the passive, months and numbers (31 Oct 2026) ──
    const GRAMMAR = ['The man is old.', 'The woman is a queen.', 'The king is not in the house.', 'I have a dog.', 'Do you have a house?', 'There is a house in the forest.', 'It is raining.', 'It snowed.', 'It is cold.', 'Is the man old?',
        'The king, who was old, died.', 'I saw the man who stole the horse.', 'The book that I read was old.', 'The town where I was born is small.',
        'The man whose son died wept.', 'The house in which I live is big.', 'The people who live in the city work hard.', 'He said that the king died.',
        'She told the king that the city fell.', 'I think the war is over.', 'The city was built by the king.', 'The king was killed in March.',
        'Eleven soldiers came on 11 June 1760.', 'Twenty-one ships sailed to the island in 1765.',
        'He went to the market to buy bread.', 'If it rains, we will stay at home.', 'She is as tall as her brother.', 'The water is too cold to drink.',
        'Swimming in the river is dangerous.', 'How many children do you have?', 'We must leave before the sun sets.', 'Give me the book, please.',
        'Nobody knows where the treasure is.', 'He is the man I saw yesterday.', 'The road to the capital is long and dangerous.', 'Neither the king nor the queen came.',
        'The boy who found the gold became rich.', 'I have never seen such a beautiful sunset.',
        'Whose house is this?', 'Which road leads to the city?', 'The first king was wise.', 'He used to live in the mountains.', 'They kept walking until night.',
        'It began to rain.', 'What a beautiful day!', 'How beautiful the river is!', 'Nothing happened.', 'How old are you?', 'It is cold, isn\'t it?',
        'This bread is the best.', 'The rich man gave half of his money to the poor.', 'Bring me a cup of water.',
        'In 1695 the treaty divided the country into four parts.', 'The empire collapsed after the death of its last emperor.', 'Trade between the two nations grew rapidly.',
        'Borshavi, the capital of Ukhdari, lies on the coast.', 'The army, led by the king, crossed the mountains.', 'Having crossed the river, the soldiers rested.',
        'The temple, built in 800, is the oldest building in the city.', 'The country has a population of three million people.', 'The government built roads, schools and hospitals.',
        'The people of the island are farmers and fishermen.'];
    for (const id of ['ukhdari', 'arten', 'kutone']) {
        const st = stateInWorld(id, 1765);
        const lost = [];
        for (const s of GRAMMAR) {
            let r;
            try { r = translate(st, s); } catch (e) { lost.push(`${s} (${e.message})`); continue; }
            for (const m of r.missing || []) lost.push(`${m} in "${s}"`);
            // (a name only where the sentence has one: "Eleven" is no name)
            for (const sen of r.sentences) for (const w of sen.words || []) if (w.missing || (w.proper && !['Borshavi', 'Ukhdari'].includes(w.gloss))) lost.push(`${w.gloss} in "${s}"`);
        }
        if (lost.length) { failed++; console.log(`  FAIL ${id}: ${lost.slice(0, 6).join('; ')}`); } else passed++;
    }
    const one = (s) => clauses(s)[0];
    check('"the king, who was old, died": the king died, and a relative clause on "king"', one('The king, who was old, died.').verb === 'die' && one('The king, who was old, died.').subject.rel?.gap === 'subject');
    check('"the book that I read": an object gap', one('The book that I read was old.').subject.rel?.gap === 'object' && one('The book that I read was old.').verb === 'be');
    check('"the town where I was born": a gap "in" it', one('The town where I was born is small.').subject.rel?.prep === 'in');
    check('"the man who stole the horse" runs to the end', one('I saw the man who stole the horse.').object.rel?.clause.object?.head === 'horse');
    check('"he told the king that the city fell": what was told is a clause', one('She told the king that the city fell.').said?.verb === 'fall');
    check('"I saw the king die" keeps its bare verb', one('I saw the king die.').complement === 'die' && !one('I saw the king die.').said);
    check('"the city was built by the king": the king built the city', one('The city was built by the king.').subject.head === 'king' && one('The city was built by the king.').object.head === 'city');
    check('"the king was killed": they killed the king', one('The king was killed.').subject.pron?.gloss === 'they' && one('The king was killed.').object.head === 'king');
    check('"I was born" is no passive', !one('I was born in the city.').passive && one('I was born in the city.').verb === 'be born');
    check('"in March" is the month, "May you live long" a wish', one('The king was killed in March.').obliques.some((o) => o.np.month === 3) && one('May you live long!').mood === 'OPT');
    check('"eleven" is "ten one"', one('Eleven soldiers came.').subject.numParts?.join(' ') === 'ten one');
    check('"to buy bread" says what for', one('He went to the market to buy bread.').purpose?.verb === 'buy' && one('He went to the market to buy bread.').purpose?.object?.head === 'bread');
    check('"if it rains, we will stay" is two clauses', clauses('If it rains, we will stay at home.').length === 2);
    check('"before the sun sets" is a clause, "before the war" a place in time', clauses('We must leave before the sun sets.')[1]?.link === 'before' && clauses('We left before the war.').length === 1);
    check('"how many children do you have?" asks of the object', one('How many children do you have?').object?.howMany === true);
    check('"the man I saw" is a relative clause, "one day he went" is not', one('He is the man I saw yesterday.').predicate?.np?.rel?.gap === 'object' && !JSON.stringify(clauses('One day he went into the forest.')).includes('"rel"'));
    check('"neither the king nor the queen came": both, not', one('Neither the king nor the queen came.').neg && one('Neither the king nor the queen came.').subject.and?.head === 'queen');
    check('"nobody knows where the treasure is": a question within', one('Nobody knows where the treasure is.').said?.wh === 'where');
    check('"whose house is this?" asks of the owner', one('Whose house is this?').whNP?.possessor?.head === 'who');
    check('"how old are you?" keeps its quality', one('How old are you?').wh === 'how' && one('How old are you?').predicate?.adj === 'old');
    check('"he used to live" is the past', one('He used to live in the mountains.').verb === 'live' && one('He used to live in the mountains.').tense === 'PST');
    check('"they kept walking", "it began to rain": the second verb', one('They kept walking until night.').complement === 'walk' && one('It began to rain.').complement === 'rain (v)');
    check('"it is cold, isn\'t it?" is one question', clauses('It is cold, isn\'t it?').length === 1 && one('It is cold, isn\'t it?').question);
    check('"better", "the best": good, with more and most', one('It is better than nothing.').adverbs.includes('more') && one('This bread is the best.').predicate?.np?.adjs.join(' ') === 'most good');
    check('"a cup of water", "the poor"', one('Bring me a cup of water.').object?.possessor?.head === 'water' && one('Give bread to the poor.').obliques[0]?.np.head === 'people');
    check('"In 1695 the treaty...": the year, then the subject', one('In 1695 the treaty divided the country into four parts.').subject?.head === 'treaty');
    check('"after the death of its last emperor" stays a time, not a clause', clauses('The empire collapsed after the death of its last emperor.').length === 1);
    check('"Borshavi, the capital of Ukhdari, lies...": the same thing said again', one('Borshavi, the capital of Ukhdari, lies on the coast.').subject?.appos?.head === 'capital (city)');
    check('"the army, led by the king, crossed": a participle between commas', one('The army, led by the king, crossed the mountains.').subject?.rel?.clause.subject?.head === 'king');
    check('"Having crossed the river, the soldiers rested": the soldiers crossed it first', one('Having crossed the river, the soldiers rested.').subject?.head === 'soldier' && one('Having crossed the river, the soldiers rested.').link === 'after');
    check('"roads, schools and hospitals" is one list', one('The government built roads, schools and hospitals.').object?.and?.and?.head === 'hospital');
    check('"three million" is one number', one('Three million people live there.').subject?.numParts?.join(' ') === 'three million');
    check('"Arten beat Emara 3–1 in the final": names, the score as written, the last match', one('Arten beat Emara 3–1 in the final.').subject?.proper === 'arten' && one('Arten beat Emara 3–1 in the final.').object?.proper === 'emara'
        && one('Arten beat Emara 3–1 in the final.').scores?.[0] === '3–1' && one('Arten beat Emara 3–1 in the final.').obliques[0]?.np.head === 'match (game)');
    check('"was hosted by Dahe": Dahe received it', one('The tournament was hosted by Dahe.').subject?.proper === 'dahe' && one('The tournament was hosted by Dahe.').verb === 'receive');
    check('"until 1765" is until, "450,000" no year', one('His son ruled until 1765.').obliques[0]?.prep === 'until' && one('The city has 450,000 people.').object?.numParts?.join(' ') === 'four hundred fifty thousand');
    check('"the group stage", "the opening match": a noun or a participle before a noun is its quality', one('The group stage was played in June.').object?.adjs.includes('group')
        && one('The opening match was held in Borshavi.').object?.adjs.length === 1);
    check('"the road leads", "nobody lives": a verb in -s after a noun is its verb', one('Which road leads to the city?').verb === 'lead' && one('Nobody lives on the island.').verb === 'live');
    check('"was contested by several teams": several is some', one('It was contested by several teams.').subject?.quant === 'some');
    check('"Ukhdari\'s capital": a name with its \'s is still a name', one('The army reached Ukhdari\'s capital.').object?.possessor?.proper === 'ukhdari');
    check('"No bespoke trophy", "No, I will not go": none of, and the answer', one('No man came.').subject?.quant === 'none' && one('No, I will not go.').interjections.includes('no') && one('No, I will not go.').verb === 'go');
    check('"No, no.", "What a goal!": the answer said twice, and a thing exclaimed with no quality is no verb', one('No, no.').interjections.join(' ') === 'no no' && !one('No, no.').subject
        && !one('What a goal!').verb && one('What a goal!').subject?.head === 'goal (sport)' && !one('What a night!').verb);
    check('"Sleep, my child, the night is long", "Pull, brothers, pull together!": the one spoken to between commas, not the thing done', analyseEnglish('Sleep, my child, the night is long.').sentences[0].vocative?.head === 'child'
        && !one('Sleep, my child, the night is long.').object && analyseEnglish('Pull, brothers, pull together!').sentences[0].vocative?.head === 'brother'
        && !analyseEnglish('According to Suntasu Tzesonie (a 11th-century Tavalan writer), the range was called Makovonsa.').sentences[0].vocative);
    check('"hand-stitched shirts", "the newly built bridge", "the company owned by the government built", "a 32-panel hand-stitched construction": participles before and after their noun',
        one('The players wore hand-stitched shirts.').object?.adjs.includes('stitch') && one('The newly built bridge crosses the river.').verb === 'cross'
        && one('The newly built bridge crosses the river.').subject?.head === 'bridge' && one('The company owned by the government built the stadium.').verb === 'build'
        && one('A well-known singer came to the city.').subject?.adjs.includes('famous') && one('The Strom featured a 32-panel hand-stitched construction.').object?.adjs.includes('stitch'));
    check('"The longer we waited, the colder it became", "I would rather walk than ride": as one grows so does the other, and a preference',
        clauses('The longer we waited, the colder it became.')[0]?.link === 'when' && clauses('The longer we waited, the colder it became.')[1]?.predicate?.adj === 'cold'
        && one('I would rather walk than ride.').verb === 'prefer' && clauses('I would rather walk than ride.')[1]?.neg === true);
    check('"Oh river, carry me home", "Sleep now, my love", "Your eyes are like the sea", "May the sun shine": the English of songs',
        analyseEnglish('Oh river, carry me home.').sentences[0].vocative?.head === 'river' && one('Oh river, carry me home.').obliques.some((o) => o.prep === 'to' && o.np?.head === 'home')
        && !!analyseEnglish('Sleep now, my love.').sentences[0].vocative && !one('Sleep now, my love.').object && one('Your eyes are like the sea.').verb === 'be'
        && one('May the sun shine on your face.').verb === 'shine' && clauses('We were young and the world was ours.')[1]?.verb === 'belong'
        && clauses('Who will remember us when we are gone?')[1]?.tense === 'PRF' && analyseEnglish('Fly away, little bird, fly away!').sentences[0].vocative?.head === 'bird'
        && analyseEnglish('Goodbye, my friend, goodbye.').sentences[0].vocative?.head === 'friend' && one('Come home, the table is ready.').obliques.some((o) => o.np?.head === 'home'));
    check('"and was won by Estijan": what was won is the clause before\'s subject', clauses('It was held in Siana, and was won by Estijan.')[1]?.object?.pron?.gloss === 'it');
    check('"who sold the horse and bought a cow died": two verbs in the relative clause, the sentence\'s after', one('The man who sold the horse and bought a cow died.').verb === 'die' && one('The man who sold the horse and bought a cow died.').subject?.rel?.more?.length === 1);
    check('"the road to the capital is long and dangerous"', one('The road to the capital is long and dangerous.').subject.pp?.np.head === 'capital (city)' && one('The road to the capital is long and dangerous.').predicate.more?.length === 1);
    check('"since the war" is from it, "since I was a child" after a perfect the time from which', one('The city has grown since the war.').obliques[0]?.prep === 'from' && one('I have lived here since I was a child.').obliques.some((o) => o.prep === 'from' && !!o.np?.rel));
    check('"bread or fish", "in or around the city": "or" joins two things', one('He ate bread or fish.').object?.andLink === 'or' && one('They lived in or around the city.').obliques[0]?.prep === 'around');
    check('"Halvik Sorent scored twice": two names side by side are one', one('Halvik Sorent scored twice.').subject?.proper === 'halvik sorent' && one('Halvik Sorent scored twice.').verb === 'make');
    check('"two of whom were goalkeepers": a clause of its own, two of them', clauses('Each squad had 22 players, two of whom were goalkeepers.')[1]?.subject?.possessor?.pron?.gloss === 'they');
    check('"the first for which the cup was contested", "a 3–2 win"', one('It was the first for which the cup was contested.').predicate?.np?.rel?.prep === 'for'
        && one('They opened with a 3–2 win over Verusa.').obliques[0]?.np.score === '3–2' && one('They opened with a 3–2 win over Verusa.').obliques[0]?.np.head === 'victory');
    check('"the squad consisted of 18 players": had them', one('The squad consisted of 18 players.').verb === 'have' && one('The squad consisted of 18 players.').tense === 'PST');
    check('"the groups were each contested", "they all came": the quantifier back on its noun', one('The three groups were each contested.').object?.quant === 'every' && one('The three groups were each contested.').passive
        && one('They all came.').subject?.quant === 'all' && one('They all came.').verb === 'come');
    check('"the first to be hosted by Etirha", "the first woman to win": the one that was', one('It was the first to be hosted by Etirha.').predicate?.np?.rel?.clause.passive
        && one('She was the first woman to win the prize.').predicate?.np?.rel?.clause.verb === 'win');
    check('"Travel between venues was arranged by rail", "the final draw was held": the doing of it, the draw', /travel/.test(one('Travel between venues was arranged by rail.').object?.head ?? '')
        && one('The final draw for the group stage was held at the hall.').verb === 'hold' && one('The MAFVL qualifying tournament was contested by five teams.').object?.proper === 'mafvl');
    check('"2.72 goals per match", "the 1730s", "4,200 sq mi", "61&nbsp;million": figures and measures as written, one sentence', analyseEnglish('The average was 2.72 goals per match.').sentences.length === 1
        && one('The average was 2.72 goals per match.').predicate?.np?.proper === '2.72' && one('In the 1730s the city grew.').obliques[0]?.np.proper === '1730s'
        && one('It covers 4,200 sq mi.').object?.proper === 'sq mi' && one('Revenue was 61&nbsp;million.').predicate?.np?.numParts?.join(' ') === 'sixty one million');
    check('"7,491,042 square kilometres (4,654,717 sq mi), it is...", "the group-stage fixtures were shared", "known as", "As of 1765"',
        one('With an area of 7,491,042 square kilometres (4,654,717 sq mi), it is the largest desert.').verb === 'be' && one('The remaining group-stage fixtures were shared between the grounds.').verb === 'share'
        && one('The region known as the Demeeri is dry.').subject?.rel?.clause.passive && one('Amchan, commonly known as Amchan, is a republic.').verb === 'be' &&one('As of 1765, Acetoa has a population of 11 million people.').subject?.proper === 'acetoa');
    check('"who built the city and who ruled it", "which had been awarded... and which was presented": two relative clauses on one noun', one('The king who built the city and who ruled it died.').verb === 'die'
        && one('The king who built the city and who ruled it died.').subject?.rel?.more?.length === 1 && one('The cup, which had been awarded since 1668 and which was presented to the winners, was old.').subject?.rel?.more?.length === 1);
    check('"a tournament contested by the national teams", "with each team playing the others", "having been suspended"', one('It was a tournament contested by the national teams.').predicate?.np?.rel?.clause.passive
        && clauses('The group worked, with each team playing the other sides.')[1]?.verb === 'play' && clauses('Estijan was absent, having been suspended from the competition.')[1]?.object?.proper === 'estijan');
    check('"a meeting held at the headquarters", "teams eliminated at the same stage are ranked", "no rotating cup was awarded"', !!one('The bid was confirmed at a meeting held at the hall.').obliques.find((o) => o.np.rel)
        && one('Teams eliminated at the same stage are ranked by their record.').object?.rel?.clause.passive && one('No rotating cup was awarded.').object?.quant === 'none'
        && one('The king went to the city where he was crowned.').verb === 'go');
    check('"following the war", "the following year", "including the hosts"', one('Following the war, the city grew.').obliques[0]?.prep === 'after' && one('The following year the king died.').verb === 'die'
        && one('Twelve teams took part, including the hosts.').obliques.some((o) => o.prep === 'with'));
    check('"United Delet", "New Ayre", "Defending champions ... were", "Playing football was fun"', one('Defending champions United Delet were eliminated.').object?.proper === 'united delet'
        && one('New Ayre is a continent.').subject?.proper === 'new ayre' && one('Playing football was fun.').subject?.possessor?.head === 'football' && one('The new king came.').subject?.head === 'king');
    check('"all times listed are...", "the largest city the king had built": no word to open the relative clause', one('All times listed are local.').subject?.rel?.clause.passive
        && one('It was the largest city the king had built.').predicate?.np?.rel?.gap === 'object');
    check('"the old and wise king", "suffered great and long wars": two qualities joined before their noun', one('The old and wise king died.').subject?.adjs.length === 2
        && one('Aetintio suffered great and long wars.').object?.adjs.length === 2);
    check('"over 62 million", "more than 300 villages", "About 3000 people came", but "about 1700" a year', one('It has more than 300 villages.').object?.approx === 'more'
        && one('About 3000 people came.').subject?.approx === 'almost' && one('With a population of over 62 million, it is big.').verb === 'be' && one('About 1700 the king died.').verb === 'die');
    check('"is derived from", "is bounded by", "is first recorded"', one('The name is derived from Verstian.').verb === 'come' && one('It is bounded by the steppe.').verb === 'touch'
        && one('The name is first recorded in texts.').adverbs.includes('first'));
    check('"the 1660 edition was": a year before its noun counts nothing, "the 1,700 soldiers" do', !one('The 1660 edition was the second.').subject?.plural && !!one('The 1660 edition was the second.').subject?.year
        && one('The 1,700 soldiers came.').subject?.plural === true);
    check('"were either newly built or extensively redeveloped", "was later recognised", "rebuilt"', clauses('The venues were either newly built or extensively redeveloped.').length === 2
        && clauses('The venues were either newly built or extensively redeveloped.')[0].passive && one('He was widely praised.').passive && one('The road was rebuilt.').verb === 'build');
    check('"With consumption expenditures, it has...": a phrase of words with no meaning after a preposition', one('With consumption expenditures, it has the largest market.').subject?.pron?.gloss === 'it'
        && one('With consumption expenditures, it has the largest market.').verb === 'have');
    check('"the Estadio Federal Jungui", "matches level after 90 minutes were extended", "Two teams - A and B - were"', one('The Estadio Federal Jungui was big.').subject?.proper === 'estadio federal jungui'
        && one('Knockout matches level after 90 minutes were extended.').object?.rel?.clause.verb === 'be' && one('Two teams - Iainoa and Astye - were eliminated.').passive);
    check('", the tournament contested by the national teams" after a noun; "every final has been contested"; "is descended from"', one('It was the 8th edition of the Cup, the international tournament contested by the national teams.').verb === 'be'
        && one('Every final has been contested on a Saturday.').object?.quant === 'every' && one('The group is descended from the northern peoples.').verb === 'come'
        && clauses('When the king died, the soldiers fought by the river.')[1]?.verb === 'fight');
    check('"this would invoke a period", "the only title the union would win"', one('This would invoke a period of war.').verb === 'bring'
        && one('It was the only title the union would win.').predicate?.np?.rel?.clause.verb === 'win');
    check('"the only city", "the only tie to require extra time", "the goal average of 3.41 was"', one('It was the only city.').predicate?.np?.adjs.includes('single')
        && one('The only tie to require extra time was the final.').subject?.rel?.clause.verb === 'require' && one('The overall goal average of 3.41 was the highest.').verb === 'be');
    check('"is responsible for", "are largely derived from"', one('The Department is responsible for business.').verb === 'lead' && one('The protocols are largely derived from the old laws.').verb === 'come');
    check('"small but strong armies", "old but wise", "the protocols come from"', one('They kept small but strong armies.').object?.adjs.length === 2
        && one('The king was old but wise.').predicate?.more?.[0]?.link === 'but' && one('The protocols come from the old laws.').verb === 'come');
    check('"a standard of living and a safety net", "without conceding a goal", but "of hosting rights"', JSON.stringify(one('The nation has a high standard of living and a strong safety net.').object).includes('net')
        && one('Eldjo reached a final without conceding a goal.').obliques.some((o) => o.prep === 'without') && one('They won the award of hosting rights.').object?.possessor?.head !== undefined);
    check('"the home forward Joren Khaldari", "Live commentary was not provided", "the sole senior award", "no replay"', one('The home forward Joren Khaldari was recognised.').object?.proper === 'joren khaldari'
        && one('Live commentary was not yet provided.').passive && one('The sole senior award was a trophy.').verb === 'be' && one('No replay was needed.').object?.head === 'match (game)');
    check('"Following the Alzurian win it remained", "Attending dignitaries included"', one('Following the Alzurian win it remained in the union.').verb === 'remain'
        && one('Attending dignitaries included the head of state.').verb === 'include' && one('The Arten won the cup.').verb === 'win');
    check('"the hosts Lycroa", "Group B", "the top two teams"', one('The hosts Lycroa beat Raledria.').subject?.proper === 'lycroa' && one('Raledria won Group B.').object?.label === 'B'
        && one('The top two teams advanced.').subject?.adjs.includes('top') && one('In the final Arten beat Emara.').subject?.proper === 'arten');
    // (1 Nov 2026) a name and the English words after it; a past known by a synonym; lists between commas
    const len = (np) => (np ? 1 + len(np.and) : 0);
    check('"Areoix Lie took the lead", "the Ravohni Sports Park", "the FLLA Council meeting of 18 March"', one('Areoix Lie took the lead in the 34th minute.').subject?.proper === 'areoix lie'
        && one('Areoix Lie took the lead in the 34th minute.').verb === 'go' && one('They played at the Ravohni Sports Park.').obliques[0]?.np?.head === 'park'
        && one('They played at the Ravohni Sports Park.').obliques[0].np.proper === 'ravohni' && one('It was awarded at the FLLA Council meeting of 18 March 1730.').obliques.some((o) => o.np?.head === 'meeting'));
    check('"was founded in 1700" a past, "and universal health care" no clause', one('The Ayuman Football Confederation was founded in 1700.').tense === 'PST'
        && one('The Ayuman Football Confederation was founded in 1700.').passive && clauses('They have free schools and universal health care.').length === 1);
    check('"four of the venues, comprising A, B, C and D, were built", "the venues, A, B and C, were built"',
        len(one('Four of the ten venues, comprising the Estadio Mantraal, the Vairana Arena, the Lurimah Field and the Ravohni Sports Park, were newly built.').object?.possessor?.rel?.clause.object) === 4
        && len(one('The venues, Birska Memorial Stadium, Fryokar City Stadium and Komiros Field, were newly built.').object?.appos) === 3);
    const AMCHA = 'Amcha is bordered by Inrea to the west, Ocaun to the north, and the Haanian Ocean to the east.';
    check('"bordered by A to the west, B to the north and C to the east": a clause for each neighbour, "Prstreula, Ohtina and United Delet" one list',
        clauses(AMCHA).length === 3 && clauses(AMCHA).every((c) => c.object?.proper === 'amcha' && c.obliques[0]?.np?.head)
        && JSON.stringify(one('Prstreula, Ohtina and United Delet border Andsaudare.').subject).includes('prstreula'));
    check('"the award (the FLLA Vairan Ball) was given", "gold-coloured", "the 22-player squad rule", "the highest-scoring fixture", "Across the host nation,"',
        one('The Best Player award (the FLLA Vairan Ball) was given to Sahel Mavari.').passive && one('A gold-coloured ball was used in the final.').object?.adjs.includes('gold')
        && one('The 22-player squad rule was used for the last time.').object?.head === 'law' && one('The highest-scoring fixture of the round was Emara 3–2 Ohtina.').verb === 'be'
        && one('Across the host nation, the tournament was judged a success.').verb === 'judge (v)');
    // the country pages' leads
    const P85 = one('It is the 85th largest nation in the world.').predicate?.np;
    check('"the 85th largest nation" one nation with its number, "the 15th century", "has a tundra climate" one thing, "gave the child water" two',
        P85?.adjs.slice(0, 2).join(' ') === 'eighty five' && !P85.plural && one('It was built in the 15th century.').obliques[0]?.np?.adjs.includes('five')
        && one('The country has a tundra climate.').object?.adjs.includes('tundra') && one('She gave the child water.').recipient?.head === 'child');
    check('"has since been a republic" (not "because"), "Lycroa, officially the Federal Republic of Lycroa is", ", or the Federal Estijan Republic,"',
        clauses('Curata became independent in 1615 and has since been a republic.').every((c) => c.link !== 'because')
        && one('Lycroa, officially the Federal Republic of Lycroa is a country in Ayuma.').subject?.proper === 'lycroa'
        && clauses('Estijan, or the Federal Estijan Republic, is a country.').length === 1);
    check('"in west Quia", "in northwestern Central Atirha", "a country in Atirha, bordered by A on the north and B to the east"',
        one('Ashain is an island country in west Quia.').obliques[0]?.np?.adjs.includes('western') && one('Curata is a country in northwestern Central Atirha.').obliques[0]?.np?.adjs.includes('northern')
        && clauses('Curata is a country in Atirha, bordered by Raledria on the north and Fincen to the east.').length === 3);
    const SIANA = 'Siana consists of 39 provinces; it borders Darewa and Lycroa to the east, Emara to the south, and the Rianian Ocean to the west.';
    const FINCEN = 'It is bordered on the northeast by Raledria, on the northwest by Lake Uterri, and to the west by Curata.';
    check('"it borders A to the east, B to the south...", "bordered on the northeast by A, on the northwest by B", "to the south and east" one side',
        clauses(SIANA).length === 4 && clauses(SIANA)[3].object?.proper === 'rianian' && clauses(FINCEN).length === 3 && clauses(FINCEN)[1].subject?.proper === 'lake uterri'
        && clauses('Elja is bordered by the ocean to the north, and Maalle to the south and east.').length === 2);
    check('"stretched from the sea to the mountains" reached, "referred to as Cesen" called, "include Ralut and Zelvori, the holiest city" Zelvori said again',
        one('The empire stretched from the sea to the mountains.').verb === 'reach' && one('They are referred to as Cesen.').verb === 'call'
        && one('Other cities include Ralut and Zelvori, the holiest city in the land.').object?.and?.appos?.adjs.includes('holy'));
    // a participle after a comma is no command
    const DRAWN = clauses('Thirty-two nations qualified for the tournament, drawn from the seven confederations, and contested 64 matches.');
    const SHARING = clauses('It spans three time zones, sharing land borders with nine other countries.');
    check('", drawn from the confederations," done to the nations, ", sharing land borders" done by the subject, neither a command',
        DRAWN.every((c) => !c.imperative) && DRAWN[1].object?.head === 'nation' && DRAWN[2].subject?.head === 'nation'
        && !SHARING[1].imperative && SHARING[1].subject?.pron?.gloss === 'it' && SHARING[1].object?.adjs.includes('land'));
    // the World Cup pages' opening sentence
    const WC = one('The 1720 FLLA World Cup was the 13th edition of the FLLA World Cup, the quadrennial international Arraby tournament contested by the senior national teams.');
    const HELD = one('It was held in Etirha from 4 to 26 June 1720.');
    check('"the 13th edition of the FLLA World Cup, the quadrennial international Arraby tournament contested by..." said again of the cup, "from 4 to 26 June" two dates',
        !WC.object && WC.predicate?.np?.possessor?.appos?.proper === 'arraby' && HELD.obliques.filter((o) => o.np?.month === 6).length === 2);
    // and the sentences the World Cup pages share
    const ARRIVALS = one('International visitor arrivals across Dahe over the tournament period reached 280,000.');
    const TIED = clauses('If scores remained tied after extra time, the tie was decided by a penalty shoot-out.');
    check('"arrivals across Dahe over the period reached", "the road to the capital is long", "if scores remained tied", "of whom 32 were goalkeepers"',
        ARRIVALS.verb === 'reach' && ARRIVALS.subject?.pp?.np?.pp?.prep === 'over' && one('The road to the capital is long.').subject?.pp?.prep === 'to'
        && TIED[0].verb === 'remain' && TIED[0].subject?.head === 'result' && clauses('A total of 288 players were registered, of whom 32 were goalkeepers.').length === 2);
    const ANYMNA = one("Anymna's post-independence history has been checkered by continuing unrest.");
    check('"post-independence history" history after independence, "Far Lands\' economy has generally experienced", "formally the Exilium Republic"',
        ANYMNA.passive && ANYMNA.object?.head === 'history' && ANYMNA.object?.pp?.prep === 'after'
        && one("Far Lands' economy has generally experienced stable growth.").object?.head === 'growth' && one("Far Lands' economy has generally experienced stable growth.").adverbs.some((x) => /usual/.test(x))
        && one('Exilium, formally the Exilium Republic, is a country.').subject?.proper === 'exilium');
    const len2 = (np) => (np ? 1 + len2(np.and) : 0);
    check('"responsible for business, international trade, and enterprise", "include mining, tourism, and services": one list each',
        clauses('The Department is responsible for business, international trade, and enterprise.').length === 1
        && len2(one('Other major industries include mining, tourism, and services.').object) === 3);
    const TRANSPORT = one('The matchday public transport provision introduced for the tournament was retained on a permanent basis by the municipal authorities.');
    check('"the matchday public transport provision ... was retained", "Play was suspended", "the Lunava National Stadium, in the host capital Lunava, was"',
        TRANSPORT.passive && TRANSPORT.verb === 'keep' && TRANSPORT.object?.adjs.includes('public') && one('Play was suspended for thirty-six minutes.').passive
        && one('The Lunava National Stadium, in the host capital Lunava, was the largest venue.').subject?.pp?.prep === 'in');
    check('"the twelfth-largest", "the 33rd-largest", "the host group, Group C, was", "the 32-panel hand-stitched construction was retained"',
        one('It is the twelfth-largest country.').predicate?.np?.adjs.slice(0, 2).join(' ') === 'ten two' && one('It is the 33rd-largest country.').predicate?.np?.adjs.includes('three')
        && one('The host group, Group C, was the most closely contested.').verb === 'be' && one('The 32-panel hand-stitched construction was retained.').passive);
    check('"the name Anymna is first recorded ... from the explorer Breturside", "A federal parliamentary republic, Ealdorii is", "or simply the Amnants, are"',
        one('The name Anymna is first recorded in texts from the explorer Breturside in 1333.').object?.proper === 'anymna'
        && one('A federal parliamentary republic, Ealdorii is considered an emerging major power.').verb === 'think'
        && one('The Amnant Mountains or simply the Amnants, are a mountain range in Ayuma.').verb === 'be');
    check('"a centralised, unitary state wherein...", "the average annual household income in the Virauzau is", "With an estimated nominal GDP of 747 billion, it is"',
        clauses('It is a centralised, unitary state wherein the Parliament is sovereign.').length === 1
        && one('The average annual household income in the Virauzau is the highest.').verb === 'be' && one('With an estimated nominal GDP of 747 billion, it is the eighteenth-largest economy.').verb === 'be');
    const RECYCLED = one('The fissile material contained in the warheads can then be recycled for use in reactors.');
    check('"the material contained in the warheads can then be recycled" (a relative and a passive), "House Un Lie would become powerful"',
        RECYCLED.passive && !!RECYCLED.object?.rel && RECYCLED.adverbs.includes('then') && one('House Un Lie would become extremely powerful.').subject?.proper === 'house un lie');
    check('a pasted heading and a "Main article:" line end their own sentences', analyseEnglish('== History ==\nMain article: History of Vurahi\nThe city was founded in 800.').sentences.length === 3);
    const FIVE = one("Five of the ten largest cities of Estijan, including the nation's capital, Shabiran, are located in the basin.");
    check('"and officially became a republic", "Until recently Zirhou was", "Despite having one of the highest levels...", "Five of the cities, including the capital, Shabiran, are located"',
        clauses('It gained independence in 1718 and officially became a republic.')[1].subject?.pron?.gloss === 'it'
        && one('Until recently Zirhou was an independent city state.').subject?.proper === 'zirhou'
        && one('Despite having one of the highest levels of inequality, Easuhura has a high ranking.').subject?.proper === 'easuhura'
        && FIVE.verb === 'lie (down)' && FIVE.subject?.possessor?.possessor?.pp?.np?.appos?.proper === 'shabiran');
    const BUDGET = one('The total budget allocated to the 1744 FLLA World Cup by the Lycroan Arraby Federation and the federal government of Lycroa was 760 million.');
    check('"The total budget allocated to the World Cup by the federation and the government of Lycroa was 760 million", "Called the Escarail, it travels"',
        BUDGET.verb === 'be' && BUDGET.subject?.head === 'budget' && JSON.stringify(BUDGET.subject.rel).includes('lycroa')
        && one('Called the Escarail, it travels through the tunnel.').verb === 'call' && one('Called the Escarail, it travels through the tunnel.').predicate?.np?.proper === 'escarail');
    check('"The country\'s capital and largest city is Sjoran" one thing, "The king and the queen were old" two, "Located between the oceans, it is bordered" done to it',
        one("The country's capital and largest city is Sjoran.").subject?.oneThing === true && !one('The king and the queen were old.').subject?.oneThing
        && one('Located between the oceans, it is bordered to the east by the sea.').object?.pron?.gloss === 'it');
    check('"Verusa beat Raledria 2-1" past, "ranking it the largest city" what it ranked as, "the political and cultural centre of the Etirhan state" one thing',
        one('Verusa beat Raledria 2–1 in the final.').tense === 'PST' && one('They beat the drum.').tense === 'PRS'
        && clauses('The city had a population of 10,000, ranking it the largest city in the world.')[1]?.predicate?.np?.head === 'city'
        && one('Albiran is the political and cultural centre of the Etirhan state.').predicate?.np?.head === 'centre');
    check('"bounded by the mountains to the south and the ocean to the north" each, "To the east, the desert transitions", "gradually merge"',
        clauses('The desert lies within Jathua, bounded by the mountains to the south and the ocean to the north.').length === 3
        && one('To the east, the desert transitions into the Coroa.').subject?.head === 'desert' && one('Its southern parts gradually merge into the mountains.').verb === 'join');
    check('"also known as the Dyrswo Steppe" now, "formerly known as" then; "Etirha, an Atirhan economy ... in the world" said again; "the seat of", "a desert spanning across Quia"',
        one('The Dyrswo Desert, also known as the Dyrswo Steppe, is large.').subject?.rel?.clause?.tense === 'PRS' && one('The Dyrswo Desert, formerly known as the Dyrswo Steppe, is large.').subject?.rel?.clause?.tense === 'PST'
        && !!one('Albiran is the capital of Etirha, an Atirhan economy and the sixth-largest economy by GDP in the world.').predicate?.np?.possessor?.appos
        && one('It is the seat of the association.').predicate?.np?.head === 'centre' && one('It is a desert spanning across Quia.').predicate?.np?.rel?.clause?.verb === 'cover');
    check('"with Eldjo hosting twelve teams" while Eldjo hosted them, "the 1672, 1676 and 1680 editions" each, "was going to the market" went',
        clauses('The competition resumed in 1668 with Eldjo hosting twelve teams.')[1]?.subject?.proper === 'eldjo'
        && !!one('The cycle continued through the 1672, 1676 and 1680 editions.').obliques[0]?.np?.and?.and && one('She was going to the market.').verb === 'go');
    check('"The Porvuka, Vurahi\'s trade area, ... and was inhabited" said again bare; "including the Iuntega archipelago, Espirm and Malumil" a list; "albeit" although',
        !clauses("The Porvuka, Vurahi's trade area, was known as the belly of Vurahi, and was inhabited by butchers.")[1]?.object?.appos
        && one('Most of the islands, including the Iuntega archipelago, Espirm and Malumil, are situated in the lake.').subject?.pp?.np?.and?.proper === 'espirm'
        && clauses('Dahe is rich, albeit being classed as a democracy.')[1]?.link === 'although');
    check('"Widely considered a great power, Lycroa" what Lycroa is thought; "Inhabited by Jaintl people, the island" who did it; "resulting in instability" causing it',
        one('Widely considered a great power, Lycroa is part of many groups.').predicate?.np?.head === 'power (rule)'
        && one('Inhabited by Jaintl people since the 10th century, the island was named Siroaim.').subject?.proper === 'jaintl'
        && clauses('Hkuqo endured occupation during the war, resulting in prolonged instability.')[1]?.object?.head === 'instability'
        && one('Dual Cenryia finished third, the best result in their history.').verb === 'finish' && one('It was used as a means to spread the currency.').obliques[0]?.np?.head === 'way (route)');
    check('"was calculated and published by the GTU" the GTU published it, "were drawn ... and travelled by sea" they travelled, "was sold, killed, or died" killed done to it',
        clauses('The data was calculated and published by the GTU in 1765.')[1]?.subject?.proper === 'gtu'
        && clauses('The officials were drawn from the confederations and travelled to Etirha by sea.')[1]?.subject?.head === 'official'
        && clauses('The population was sold into slavery, killed, or died of disease.')[1]?.passive === true
        && clauses('The economy stands at 256 billion, placing it 56th worldwide, with a GDP of 12,467.')[1]?.object?.pron?.gloss === 'it');
    check('"warned the people not to eat the fish" the eating is not, "ran faster" a comparative, "There was once a king", "said the old man" the speaker, "told his wife what had happened"',
        one('The priest warned the people not to eat the fish.').neg === false && one('The priest warned the people not to eat the fish.').purpose?.neg === true
        && one('The boy ran faster than his brother.').adverbs.includes('fast')
        && one('There was once a king who had seven daughters.').existential === true && one('There was once a king who had seven daughters.').subject?.head === 'king'
        && analyseEnglish('"Come here," said the old man.').sentences.flatMap((x) => x.clauses)[1]?.subject?.head === 'man (human)'
        && analyseEnglish('"Where are you going?" asked the boy.').sentences.flatMap((x) => x.clauses)[1]?.subject?.head === 'boy'
        && one('He told his wife what had happened.').said?.verb === 'happen');
    check('"Does the road lead to the sea?", "Did the war end?" the verb after the subject, "A week ago, a stranger arrived", "took place" happened, "Attempts at reform failed"',
        one('Does the road lead to the sea?').verb === 'lead' && one('Does the road lead to the sea?').subject?.head === 'road' && one('Did the war end?').tense === 'PST' && one('Did the war end?').subject?.head === 'war'
        && one('How much does the bread cost?').verb === 'cost'
        && one('A week ago, a stranger arrived in the town.').verb === 'arrive' && one('A week ago, a stranger arrived in the town.').subject?.head === 'stranger'
        && one('The final took place at the stadium.').verb === 'happen'
        && one('Attempts at reform failed.').verb === 'fail' && one('Attempts at a settlement happened over the century.').verb === 'happen'
        && one('I will give you whatever you wish.').object?.rel?.gap === 'object');
    check('"there lived an old shepherd" he lived, "the eldest son", "whom everyone called a fool" what he was called, "whoever brings me water will have my house"',
        one('In a village there lived an old shepherd.').subject?.head === 'shepherd' && one('In a village there lived an old shepherd.').verb === 'live'
        && one('The eldest son was lazy.').subject?.adjs.includes('old')
        && one('The boy, whom everyone called a fool, was kind.').subject?.rel?.gap === 'object' && one('The boy, whom everyone called a fool, was kind.').subject?.rel?.clause?.predicate?.np?.head === 'fool'
        && one('The youngest, whom everyone called a fool, was gentle.').subject?.rel?.gap === 'object'
        && one('Whoever brings me water will have my house.').verb === 'have' && one('Whoever brings me water will have my house.').subject?.rel?.clause?.object?.head === 'water');
    check('"a widely spoken language", "a tightly contested group": the -ly word a quality of the noun; "Three individual awards and one prize were presented" one subject',
        one('It is a widely spoken language.').predicate?.np?.adjs.includes('wide')
        && one('Verusa topped a tightly contested group.').object?.adjs.length >= 2
        && clauses('Three individual awards and one prize were presented.').length === 1 && one('Three individual awards and one prize were presented.').verb === 'give'
        && one('Until the Ashani ultimately established control of the coast, the king ruled.').link === 'until' && one('Until the Ashani ultimately established control of the coast, the king ruled.').subject?.proper === 'ashani');
    check('"was assassinated", "were issued", "are excluded", "were crowned champions": verbs the wiki uses after "was" said with the nearest the languages have',
        one('The king was assassinated in 1700.').verb === 'kill' && one('The king was assassinated in 1700.').passive === true
        && one('New coins were issued in 1760.').verb === 'give' && one('Lycroa were crowned champions.').predicate?.np?.head === 'champion'
        && one('They are excluded from the table.').verb === 'leave' && one('The office issues guidelines.').object?.head === 'law');
    check('A story read whole: "Outside stood a young soldier", "May I come in?", "In the morning he thanked her", "Years later", "now a general", "built last winter", "so beautiful that"',
        one('Outside stood a young soldier.').subject?.head === 'soldier' && one('In the corner sat an old man.').verb === 'sit'
        && one('"May I come in?" he asked.').modal === 'can' && one('In the morning he thanked her.').subject?.pron?.gloss === 'he'
        && one('Years later, a carriage stopped outside her house.').verb === 'stop' && one('The soldier, now a general, had come.').subject?.appos?.head === 'general (n)'
        && one('The bridge that the soldiers built last winter has collapsed.').verb === 'collapse'
        && clauses('The temple was so beautiful that people came to see it.')[1]?.verb === 'come'
        && clauses('Nobody believed the boy, because he had lied before.')[1]?.object?.head === 'lie (untruth)');
    check('"has lived here since she was a child" the time from which, "Since you are tired, rest" because, "a short-lived republic"',
        one('She has lived here since she was a child.').obliques.some((o) => o.prep === 'from' && o.np?.head === 'time' && !!o.np?.rel)
        && one('Since you are tired, you should rest.').link === 'because'
        && one('A short-lived republic was established.').object?.adjs.includes('short'));
    check('"after Taval, Emara, and Praesyu demanded its independence", "while Siana and Jshain drew": the clause a linking word opens takes the whole list of names',
        clauses('Etretes declared independence after Taval, Emara, and Praesyu demanded its independence.')[1]?.link === 'after'
        && clauses('Etretes declared independence after Taval, Emara, and Praesyu demanded its independence.')[1]?.subject?.and?.and?.proper === 'praesyu'
        && clauses('Finae eliminated Chaenia 2–1, while Siana and Jshain drew 2–2.')[1]?.link === 'while'
        && clauses('After the Kaastini Invasion of Alzuria, Hkuqo and the rest of the empire were fragmented.').length === 1);
    check('"marked the beginning of Iainoan rule" a noun, no clause; "in the mid 14th century" the middle of it; "decimated and depopulated"',
        !one('The wars marked the beginning of Iainoan rule in the mountains.').said && one('The wars marked the beginning of Iainoan rule in the mountains.').object?.possessor?.head === 'law'
        && one('It was claimed in the mid 14th century.').obliques.some((o) => o.np?.head === 'middle')
        && clauses('The country was decimated and depopulated.')[1]?.verb === 'empty');
    check('A market story: "\"Three for a coin,\" replied the old man" the man answered, "said that everyone already knew", "getting married", "got home", "as far as the bridge"',
        analyseEnglish('"Three for a coin," replied the old man, "but they are very sweet."').sentences.flatMap((x) => x.clauses).some((c) => c.subject?.head === 'man (human)' && c.verb === 'reply')
        && one('The girl said that everyone already knew.').said?.verb === 'know'
        && one('The prince is getting married next month.').verb === 'marry' && clauses('When she got home, her mother was cooking.')[0]?.verb === 'arrive'
        && one('They walked as far as the bridge.').obliques[0]?.prep === 'to'
        && clauses('In reaction, Easuhura then invaded the island.').some((c) => c.verb === 'invade' && c.subject?.proper === 'easuhura'));
    check('"The land was bare", "The attack was sudden": a quality after "was", no verb through a synonym\'s other sense; "was able to" could',
        one('The land was bare.').verb === 'be' && one('The land was bare.').predicate?.adj === 'empty' && one('The attack was sudden.').verb === 'be'
        && one('He was able to swim.').modal === 'can' && one('He was able to swim.').tense === 'PST');
    check('Directions and a recipe: "for twenty minutes" minutes (not hours), "let it rest", "To reach the temple, follow the river", "turn right at the well", "if you get lost"',
        one('Cook it for twenty minutes.').obliques.some((o) => o.np?.head === 'minute') && one('The match lasted ninety minutes.').obliques.some((o) => o.np?.head === 'minute')
        && clauses('Take the pot off the fire and let it rest.')[1]?.complement === 'rest'
        && one('To reach the temple, follow the river.').verb === 'follow' && one('To reach the temple, follow the river.').purpose?.verb === 'reach'
        && one('Turn right at the well.').adverbs.includes('right (side)') && clauses('If you get lost, ask a shepherd.')[0]?.verb === 'lose'
        && one('The temple is behind a row of tall trees.').obliques[0]?.np?.head === 'line');
    check('A village: "built of grey stone and roofed with slate", "Once a year", "the surrounding valleys", "the villagers keep sheep"',
        clauses('Most of its houses are built of stone and roofed with slate.')[1]?.verb === 'cover' && one('Once a year, the fair is held in the square.').obliques.some((o) => o.np?.head === 'year')
        && one('Visitors come from the surrounding valleys.').obliques[0]?.np?.adjs.includes('near') && one('The villagers keep sheep.').subject?.head === 'person');
    check('"anyone who steals will be punished" a relative on "someone", "a village called Bero lies on the coast" a name, "put the book back on the shelf"',
        one('Anyone who steals will be punished.').object?.rel?.gap === 'subject'
        && one('A village called Bero lies on the coast.').verb === 'lie (down)' && !!one('A village called Bero lies on the coast.').subject?.rel
        && one('The king called Verusa to war.').verb === 'call'
        && one('He put the book back on the shelf.').object?.head === 'book' && one('He put the book back on the shelf.').adverbs.includes('back (adv)'));
    check('"and let the horse go" he let it, "sold by my brother" the brother sold it, "The king, formerly a soldier, ruled", "The wolves, hungry and cold, came"',
        clauses('He cut the rope and let the horse go.')[1]?.subject?.pron?.gloss === 'he'
        && clauses('The house was built by my father and sold by my brother.')[1]?.subject?.head === 'brother'
        && one('The king, formerly a soldier, ruled for ten years.').verb === 'rule' && one('The king, formerly a soldier, ruled for ten years.').subject?.appos?.head === 'soldier'
        && one('The wolves, hungry and cold, came down from the hills.').verb === 'come' && one('The wolves, hungry and cold, came down from the hills.').subject?.adjs.includes('hungry'));
    check('"She has seen the sea" the perfect (not a bare past), "were tired, hungry, and far from home" three qualities, "is hilly, rocky, or gravelly desert" a desert',
        one('She has seen the sea.').tense === 'PRF' && one('He had seen the king.').tense === 'PST' && one('The letter was written in 1700.').tense === 'PST'
        && one('The soldiers were tired, hungry, and far from home.').predicate?.more?.length === 2
        && one('The land is hilly, rocky, or gravelly desert.').predicate?.np?.head === 'desert');
    check('"the king quickly built a wall", "Iainoa formally proclaimed independence": an adverb in -ly between the subject and its verb leaves the verb a verb',
        one('The king quickly built a wall.').verb === 'build' && one('The king quickly built a wall.').adverbs.includes('quick')
        && one('Iainoa formally proclaimed independence.').object?.head === 'independence' && one('She slowly walks to the river.').verb === 'walk');
    check('"The river rises in the hills, flows through the capital, and reaches the sea": each verb after a comma the river\'s, no command',
        clauses('The river rises in the hills, flows through the capital, and reaches the sea.').every((c) => c.subject?.head === 'river' && !c.imperative)
        && clauses('Cruthi Anoso is situated in the ocean, is part of South Mahea, and is inhabited by farmers.')[1].subject?.proper === 'cruthi anoso');
    check('"a hotspot as well as the Virauza Region", "pursued industrialisation, and the decisive battle": "and" joins the thing to the one before, not a second object',
        one('It has a port as well as an airport.').object?.and?.head === 'airport'
        && one('They won after the long campaign, and the decisive battle.').obliques.some((o) => o.np.and?.head === 'battle'));
    check('"its three largest areas (excluding Albiran) are", ", as it is not possible", "Finae, officially the Republic of Finae, and formerly known as Esduna, is"',
        clauses("Etirha's capital is Albiran, and its three largest areas (excluding Albiran) are Lunru and Dazmir.")[1]?.subject?.head === 'area'
        && clauses('It should be used with caution, as it is not possible to be sure.')[1]?.link === 'because'
        && clauses('Finae, officially the Republic of Finae, and formerly known as Esduna, is a country.').some((c) => c.verb === 'be' && c.subject && !c.imperative));
    check('"made them the first nation", "elected him president", "was judged a success", "is considered a major power": the second thing what the first became',
        one('It made them the first nation to retain the competition.').predicate?.np?.head === 'nation' && one('They elected him president.').object?.pron?.gloss === 'he'
        && one('The tournament was judged a success.').predicate?.np?.head === 'success' && one('It is considered an emerging major power.').object?.pron?.gloss === 'it'
        && one('She gave the child water.').recipient?.head === 'child');
    check('"was branded the Lanara", "the table below lists the leading nations"',
        one('The ball was branded the Lanara.').verb === 'call' && one('The table below lists the leading goalscoring nations.').object?.head === 'nation');
}

// ── The third wave of concepts (31 Oct 2026, DJ: "Yes, add the wave"): the wiki's own words ──
console.log('── The wiki\'s censuses, economies and governments arrive whole ──');
{
    const WAVE = ['The 1760 census counted the population of the territory.', 'Agricultural exports and tourism support the economy.',
        'The coup ended the dictatorship, and a democratic government was elected.', 'Irrigation and mining are important, and the infrastructure is technological.',
        'The gross domestic product is 2,400,000,000,000.', 'The sparsely populated interior has an ethnic minority and the tallest skyscraper.', 'With consumption expenditures, it has the largest market.'];
    for (const id of ['ukhdari', 'lycroan', 'kutone']) {
        const st = stateInWorld(id, 1765);
        const lost = [];
        for (const s of WAVE) {
            const r = translate(st, s);
            for (const m of r.missing || []) lost.push(`${m} in "${s}"`);
            for (const sen of r.sentences) for (const w of sen.words || []) if (w.missing) lost.push(`${w.gloss} in "${s}"`);
        }
        if (lost.length) { failed++; console.log(`  FAIL ${id}: ${lost.slice(0, 5).join('; ')}`); } else passed++;
    }
}

// ── A meaning a noun and a verb share (2 Nov 2026): "answered" is the verb, with its tense, not the noun "answer" ──
console.log('── A verb that shares its meaning with a noun keeps its tense ──');
{
    const st = stateInWorld('kutone', 1765);
    const gl = (s) => translate(st, s).sentences.flatMap((x) => (x.words || []).map((w) => w.gloss)).join(' ');
    const ok = /answer-PST/.test(gl('The old man answered.')) && /start-PST/.test(gl('The war started in 1700.'));
    if (ok) passed++; else { failed++; console.log(`  FAIL ${gl('The old man answered.')} | ${gl('The war started in 1700.')}`); }
}

// ── The north wind and the sun (2 Nov 2026): "First the wind blew" keeps its verb; "the stronger one" is one, not people ──
console.log('── A story\'s first, second and stronger ──');
{
    const st = stateInWorld('kutone', 1765);
    const gl = (s) => translate(st, s).sentences.flatMap((x) => (x.words || []).map((w) => w.gloss)).join(' ');
    const check = (name, cond, shown) => { if (cond) passed++; else { failed++; console.log(`  FAIL ${name}: ${shown}`); } };
    check('"First the north wind blew very hard." has its verb', /blow[.-]PST/.test(gl('First the north wind blew very hard.')), gl('First the north wind blew very hard.'));
    check('"First we ate, then we slept." has both verbs', /eat[.-]PST/.test(gl('First we ate, then we slept.')) && /sleep[.-]PST/.test(gl('First we ate, then we slept.')), gl('First we ate, then we slept.'));
    check('"Second, the river rose." is no verb "to second"', /rise[.-]PST/.test(gl('Second, the river rose.')) && !/second \(v\)/.test(gl('Second, the river rose.')), gl('Second, the river rose.'));
    check('"The stronger one will win." is no "people"', !/people/.test(gl('The stronger one will win.')), gl('The stronger one will win.'));
    check('"The poor will eat." is still poor people', /people/.test(gl('The poor will eat.')), gl('The poor will eat.'));
    check('"First prize went to the king." keeps its first prize', /first/.test(gl('First prize went to the king.')) && /go[.-]PST/.test(gl('First prize went to the king.')), gl('First prize went to the king.'));
}

// ── Reading back (31 Oct 2026): a translation read back word by word ──
console.log('── A translation reads back to its words ──');
{
    const { readBack } = await import('../js/engine/text/readback.js');
    const { TEXTS, fillText } = await import('../js/engine/text/texts.js');
    const lines = TEXTS.flatMap((t) => { const f = fillText(t, { country: 'Ukhdari', city: 'Borshavi' }); return [f.title, ...f.paragraphs]; });
    for (const id of ['ukhdari', 'arten', 'kutone']) {
        const st = stateInWorld(id, 1765);
        let words = 0, read = 0;
        for (const s of lines) {
            const t = translate(st, s);
            for (const x of readBack(st, t.sentences.map((y) => y.spelling).join(' ')).sentences) for (const w of x.words) { words++; if (w.readings.length || w.name) read++; }
        }
        // the words the translator made on the spot (a derived word the language never had) are the only ones it may not read
        if (read / words >= 0.95) passed++; else { failed++; console.log(`  FAIL ${id}: read back ${read} of ${words} words`); }
    }
    const st = stateInWorld('ukhdari', 1765);
    const back = (s) => readBack(st, translate(st, s).sentences.map((y) => y.spelling).join(' ')).sentences.map((x) => x.english).join(' ');
    // (a word may read more than one way where the language has words alike, as the rerolled Ukhdari's "went" and "died"
    // are: what is asked is that the meaning is among its readings, wherever the language puts it)
    const readings = (s) => readBack(st, translate(st, s).sentences.map((y) => y.spelling).join(' ')).sentences.flatMap((x) => x.words.flatMap((w) => w.readings.map((r) => r.english)));
    const among = (s, ...words) => { const rs = readings(s); return words.every((w) => rs.some((r) => new RegExp(`\\b${w}\\b`).test(r || ''))); };
    const check = (name, cond) => { if (cond) passed++; else { failed++; console.log(`  FAIL ${name}`); } };
    check('"He went to the market to buy bread." reads back with "went" and "bread"', among('He went to the market to buy bread.', 'went', 'bread'));
    check('"The war began in March." reads back with its month', /\bMarch\b/.test(back('The war began in March.')) && among('The war began in March.', 'war'));
    check('"The king came and the people wept." reads back with both verbs and its "and"', /\bcame and\b/.test(back('The king came and the people wept.')) && /\bwept\b/.test(back('The king came and the people wept.')));
    check('"He said that the king died." reads back with "that"', /\bthat\b/.test(back('He said that the king died.')) && among('He said that the king died.', 'said', 'king', 'died'));
}

// ── Whole turns of English: two-word verbs, "not have to", "too ... to", wishes, the quality first (22 Dec 2026) ──
console.log('── Turns of English that say more than their words ──');
{
    const { analyseEnglish } = await import('../js/engine/text/translate.js');
    const TURNS = ['They gave up after two days.', 'He got up early.', 'She looked after the children.', 'The war broke out in the north.', 'She found out the truth.', 'We ran out of water.',
        'He ran out of the house.', 'He put on his hat.', 'He put the book on the table.', 'She turned off the light.', 'The child was named after the king.', 'He sinned, but the priest forgave him.', 'It is raining.',
        'He has been working here for ten years.', 'It was evening.', 'You do not have to pay.', 'Not all birds fly.', 'He is too old to fight.', 'He looked at her as if she were a ghost.', 'I wish I had a horse.',
        'If I were king, I would free the slaves.', 'What I want is peace.', 'Let there be light.', 'Peace be with you.', 'Holy is your name.', 'Blessed are the poor.', 'She lit a candle at the altar and asked for forgiveness.',
        'The pilgrims sang hymns.', 'The ice melted and the sword rusted.', 'In the year 1661 the Great War began.'];
    const st = stateInWorld('standard-dahen', 1765);
    const lost = TURNS.flatMap((s) => (translate(st, s).missing || []).map((m) => `${m} in "${s}"`));
    if (lost.length) { failed++; console.log(`  FAIL standard-dahen: ${lost.join('; ')}`); } else passed++;
    const said = (s) => analyseEnglish(s).sentences[0].clauses;
    const check = (name, cond) => { if (cond) passed++; else { failed++; console.log(`  FAIL ${name}`); } };
    for (const [s, verb] of [['They gave up after two days.', 'surrender'], ['He got up early.', 'rise'], ['She looked after the children.', 'guard'], ['The war broke out in the north.', 'begin'],
        ['She found out the truth.', 'discover'], ['We ran out of water.', 'finish'], ['He ran out of the house.', 'run'], ['He put on his hat.', 'wear'], ['He put the book on the table.', 'put'], ['He sinned, but the priest forgave him.', 'sin (v)'],
        ['It is raining.', 'rain (v)'], ['He has been working here for ten years.', 'work (v)']]) check(`"${s}" is said with "${verb}" (${said(s)[0].verb})`, said(s)[0].verb === verb);
    check('"It was evening." makes no verb of the evening', !/evening/.test(said('It was evening.')[0].verb || ''));
    check('"You do not have to pay." denies a need', said('You do not have to pay.')[0].neg === true && JSON.stringify(said('You do not have to pay.')).includes('need'));
    check('"He is too old to fight." says he cannot', said('He is too old to fight.').length === 2 && said('He is too old to fight.')[1].neg === true);
    check('"If I were king, I would free the slaves." is two clauses', said('If I were king, I would free the slaves.').length === 2);
}

// ── Being, having and the weather, each language's way (26 Dec 2026) ──
console.log('── "be", "have" and "it rains" are said as each language says them ──');
{
    const { PREDICATION } = await import('../js/engine/syntax/predication.js');
    const check = (name, cond) => { if (cond) passed++; else { failed++; console.log(`  FAIL ${name}`); } };
    const base = stateInWorld('emaran', 1765);
    /** Emaran with one way set, and the rest as English has them. */
    const as = (ways, text) => translate({ ...base, syntax: { ...base.syntax, copula: 'verb', adjectivePredicate: 'copula', locative: 'be', possession: 'have', existential: 'be', weather: 'dummy', ...ways } }, text).sentences[0];
    const gloss = (ways, text) => as(ways, text).gloss;
    check('no verb "is": "the woman is a queen" is two nouns', !/be/.test(gloss({ copula: 'zero' }, 'The woman is a queen.')) && /be-/.test(gloss({}, 'The woman is a queen.')));
    check('no verb "is" only in the present', /be[-.]/.test(gloss({ copula: 'zero' }, 'The woman was a queen.')));
    check('no verb "is" only of a third person', /be[-.]/.test(gloss({ copula: 'zero-third' }, 'I am a queen.')) && !/be[-.]/.test(gloss({ copula: 'zero-third' }, 'She is a queen.')));
    check('a pronoun for "is"', /COP/.test(gloss({ copula: 'pronoun' }, 'The woman is a queen.')));
    check('an adjective takes the verb\'s endings', /old-PRS|old\.PRS/.test(gloss({ adjectivePredicate: 'verbal' }, 'The man is old.')));
    check('"stand" for being somewhere', /stand/.test(gloss({ locative: 'stand' }, 'The king is in the house.')) && !/stand/.test(gloss({ locative: 'stand' }, 'The king is old.')));
    check('"at me is a dog": the owner in the place case, no "have"', /LOC|DAT/.test(gloss({ possession: 'locative' }, 'I have a dog.')) && !/have/.test(gloss({ possession: 'locative' }, 'I have a dog.')));
    check('"I am with a dog", "as for me, a dog is", "my dog is"', ['comitative', 'topic', 'genitive'].every((p) => /be[-.]/.test(gloss({ possession: p }, 'I have a dog.')) && !/have/.test(gloss({ possession: p }, 'I have a dog.'))));
    check('"there is" with "have"', /have/.test(gloss({ existential: 'have' }, 'There is a house in the forest.')));
    check('"it rains" with no "it"; "rain falls"; "the sky rains"', !/\bit\b/.test(gloss({ weather: 'bare' }, 'It is raining.')) && /rain.*fall|fall.*rain/.test(gloss({ weather: 'falls' }, 'It is raining.')) && /sky.*rain|rain.*sky/.test(gloss({ weather: 'sky' }, 'It is raining.')));
    check('every way is said with no missing word', Object.entries(PREDICATION).every(([k, t]) => t.every(([v]) => !/⟨/.test(['I have a dog.', 'It is raining.', 'The man is old.', 'There is a house in the forest.'].map((x) => gloss({ [k]: v }, x)).join(' ')))));
}

console.log(`${passed} passed, ${failed} ${failed === 1 ? 'FAILED' : 'failed'}.`);
process.exit(failed ? 1 : 0);
