/**
 * The wider vocabulary (DJ, 30 Oct 2026: "the level of complexity of like
 * how many words are actually being used and what they mean and the how big
 * is the dictionary"). The concept list (swadesh.js) gave each language some
 * 760 roots and, with derivation, about 1,450 meanings: the size of High
 * Valyrian, half of Dothraki, and a fraction of a living language. These are
 * the next 640 or so: the everyday words of a farming, trading, writing
 * world (the parts of the body a doctor names, the beasts and plants of the
 * field and the wild, the tools of the house and the workshop, the offices
 * of a state, the words of a faith and of a war, the finer words of thought
 * and speech), each with its part of speech and its domain.
 *
 * They come after every other concept (swadesh.js conceptList, tier 4) and
 * each draws from a stream of its own (roots.js streamFor; derivation.js
 * `fresh`), so adding them changes no word a language already had. A
 * family's `lexiconSize` (data/lang-config.json) says how far down the list
 * it reaches.
 *
 * Each entry is [gloss, part of speech, semantic domain].
 */

export const WIDER = [
    // body
    ['eyebrow', 'n', 'body'], ['eyelash', 'n', 'body'], ['eyelid', 'n', 'body'], ['nostril', 'n', 'body'], ['jaw', 'n', 'body'], ['gum (mouth)', 'n', 'body'],
    ['beard', 'n', 'body'], ['moustache', 'n', 'body'], ['wrist', 'n', 'body'], ['ankle', 'n', 'body'], ['hip', 'n', 'body'], ['waist', 'n', 'body'],
    ['navel', 'n', 'body'], ['thigh', 'n', 'body'], ['calf (leg)', 'n', 'body'], ['sole (of foot)', 'n', 'body'], ['palm (of hand)', 'n', 'body'], ['knuckle', 'n', 'body'],
    ['joint', 'n', 'body'], ['muscle', 'n', 'body'], ['nerve', 'n', 'body'], ['stomach', 'n', 'body'], ['bladder', 'n', 'body'], ['womb', 'n', 'body'],
    ['spine', 'n', 'body'], ['chest', 'n', 'body'], ['armpit', 'n', 'body'], ['nipple', 'n', 'body'], ['pus', 'n', 'body'], ['phlegm', 'n', 'body'],
    ['urine', 'n', 'body'], ['dung', 'n', 'body'], ['saliva', 'n', 'body'], ['blister', 'n', 'body'], ['bruise', 'n', 'body'], ['fever', 'n', 'body'],
    ['cough', 'v', 'body'], ['itch', 'v', 'body'], ['sneeze', 'v', 'body'], ['yawn', 'v', 'body'], ['limb', 'n', 'body'], ['flesh', 'n', 'body'],
    ['bleed', 'v', 'body'], ['heal', 'v', 'body'], ['plague', 'n', 'body'], ['pregnant', 'adj', 'body'],
    // animal: Earth's names as stand-ins for Andah's own beasts (DJ, 30 Oct 2026: "Earth stand-ins" for the wild ones, until he names
    // them); its tamed ones are his own, on his domestication map (lexicon/species.js)
    ['lion', 'n', 'animal'], ['tiger', 'n', 'animal'], ['elephant', 'n', 'animal'], ['camel', 'n', 'animal'], ['donkey', 'n', 'animal'], ['mule', 'n', 'animal'],
    ['calf (animal)', 'n', 'animal'], ['lamb', 'n', 'animal'], ['foal', 'n', 'animal'], ['puppy', 'n', 'animal'], ['cub', 'n', 'animal'], ['rat', 'n', 'animal'],
    ['bat (animal)', 'n', 'animal'], ['owl', 'n', 'animal'], ['hawk', 'n', 'animal'], ['dove', 'n', 'animal'], ['swan', 'n', 'animal'], ['parrot', 'n', 'animal'],
    ['sparrow', 'n', 'animal'], ['turtle', 'n', 'animal'], ['lizard', 'n', 'animal'], ['crocodile', 'n', 'animal'], ['whale', 'n', 'animal'], ['dolphin', 'n', 'animal'],
    ['shark', 'n', 'animal'], ['eel', 'n', 'animal'], ['oyster', 'n', 'animal'], ['octopus', 'n', 'animal'], ['beetle', 'n', 'animal'], ['butterfly', 'n', 'animal'],
    ['moth', 'n', 'animal'], ['mosquito', 'n', 'animal'], ['flea', 'n', 'animal'], ['wasp', 'n', 'animal'], ['scorpion', 'n', 'animal'], ['leech', 'n', 'animal'],
    ['snail', 'n', 'animal'], ['toad', 'n', 'animal'], ['boar', 'n', 'animal'], ['buffalo', 'n', 'animal'], ['monkey', 'n', 'animal'], ['squirrel', 'n', 'animal'],
    ['otter', 'n', 'animal'], ['seal (animal)', 'n', 'animal'], ['vulture', 'n', 'animal'], ['heron', 'n', 'animal'], ['locust', 'n', 'animal'], ['termite', 'n', 'animal'],
    ['mare', 'n', 'animal'], ['stallion', 'n', 'animal'], ['ram', 'n', 'animal'], ['hen', 'n', 'animal'], ['cock', 'n', 'animal'], ['prey', 'n', 'animal'],
    ['herd (animals)', 'n', 'animal'], ['flock', 'n', 'animal'], ['den', 'n', 'animal'], ['scale (fish)', 'n', 'animal'], ['fin', 'n', 'animal'], ['beak', 'n', 'animal'],
    ['hoof', 'n', 'animal'], ['paw', 'n', 'animal'],
    // plant: Earth's names as stand-ins for Andah's own (as the animals)
    ['oak', 'n', 'plant'], ['pine', 'n', 'plant'], ['palm (tree)', 'n', 'plant'], ['willow', 'n', 'plant'], ['birch', 'n', 'plant'], ['cedar', 'n', 'plant'],
    ['bamboo', 'n', 'plant'], ['cotton', 'n', 'plant'], ['flax', 'n', 'plant'], ['hemp', 'n', 'plant'], ['olive', 'n', 'plant'], ['grape', 'n', 'plant'],
    ['apple', 'n', 'plant'], ['pear', 'n', 'plant'], ['fig', 'n', 'plant'], ['date (fruit)', 'n', 'plant'], ['onion', 'n', 'plant'], ['garlic', 'n', 'plant'],
    ['pepper', 'n', 'plant'], ['cabbage', 'n', 'plant'], ['pea', 'n', 'plant'], ['lentil', 'n', 'plant'], ['millet', 'n', 'plant'], ['maize', 'n', 'plant'],
    ['oats', 'n', 'plant'], ['rye', 'n', 'plant'], ['herb', 'n', 'plant'], ['weed', 'n', 'plant'], ['bush', 'n', 'plant'], ['hay', 'n', 'plant'],
    ['straw', 'n', 'plant'], ['sap', 'n', 'plant'], ['resin', 'n', 'plant'], ['pollen', 'n', 'plant'], ['blossom', 'n', 'plant'], ['sprout', 'n', 'plant'],
    ['stem', 'n', 'plant'], ['husk', 'n', 'plant'], ['kernel', 'n', 'plant'], ['gourd', 'n', 'plant'], ['melon', 'n', 'plant'], ['wilt', 'v', 'plant'],
    ['bloom', 'v', 'plant'], ['rot', 'v', 'plant'], ['timber', 'n', 'plant'], ['firewood', 'n', 'plant'], ['jungle', 'n', 'plant'], ['grove', 'n', 'plant'],
    ['tuber', 'n', 'plant'],
    // food
    ['flour', 'n', 'food'], ['dough', 'n', 'food'], ['butter', 'n', 'food'], ['cream', 'n', 'food'], ['sugar', 'n', 'food'], ['vinegar', 'n', 'food'],
    ['spice', 'n', 'food'], ['porridge', 'n', 'food'], ['stew', 'n', 'food'], ['broth', 'n', 'food'], ['sausage', 'n', 'food'], ['cake', 'n', 'food'],
    ['tea', 'n', 'food'], ['juice', 'n', 'food'], ['liquor', 'n', 'food'], ['feast', 'n', 'food'], ['breakfast', 'n', 'food'], ['supper', 'n', 'food'],
    ['taste', 'n', 'food'], ['slice', 'n', 'food'], ['crumb', 'n', 'food'], ['knead', 'v', 'food'], ['fry', 'v', 'food'], ['ferment', 'v', 'food'],
    ['sip', 'v', 'food'], ['chew', 'v', 'food'], ['swallow', 'v', 'food'], ['lick', 'v', 'food'], ['starve', 'v', 'food'], ['fast (abstain)', 'v', 'food'],
    ['hungry', 'adj', 'food'], ['thirsty', 'adj', 'food'], ['sweets', 'n', 'food'], ['dried meat', 'n', 'food'],
    // tool
    ['saw', 'n', 'tool'], ['chisel', 'n', 'tool'], ['drill', 'n', 'tool'], ['nail (metal)', 'n', 'tool'], ['pin', 'n', 'tool'], ['comb', 'n', 'tool'],
    ['mirror', 'n', 'tool'], ['key', 'n', 'tool'], ['lock', 'n', 'tool'], ['chain', 'n', 'tool'], ['spoon', 'n', 'tool'], ['fork', 'n', 'tool'],
    ['plate', 'n', 'tool'], ['bowl', 'n', 'tool'], ['jar', 'n', 'tool'], ['barrel', 'n', 'tool'], ['bucket', 'n', 'tool'], ['broom', 'n', 'tool'],
    ['brush', 'n', 'tool'], ['lamp', 'n', 'tool'], ['candle', 'n', 'tool'], ['torch', 'n', 'tool'], ['anvil', 'n', 'tool'], ['tongs', 'n', 'tool'],
    ['spade', 'n', 'tool'], ['hoe', 'n', 'tool'], ['sickle', 'n', 'tool'], ['scythe', 'n', 'tool'], ['sieve', 'n', 'tool'], ['loom', 'n', 'tool'],
    ['spindle', 'n', 'tool'], ['scales (weighing)', 'n', 'tool'], ['whip', 'n', 'tool'], ['saddle', 'n', 'tool'], ['anchor', 'n', 'tool'], ['mast', 'n', 'tool'],
    ['raft', 'n', 'tool'], ['sledge', 'n', 'tool'], ['wagon', 'n', 'tool'], ['harness', 'n', 'tool'], ['tool', 'n', 'tool'], ['box', 'n', 'tool'],
    ['handle', 'n', 'tool'], ['blade', 'n', 'tool'], ['lid', 'n', 'tool'], ['trap', 'n', 'tool'],
    // dwelling
    ['tent', 'n', 'dwelling'], ['hut', 'n', 'dwelling'], ['palace', 'n', 'dwelling'], ['castle', 'n', 'dwelling'], ['fortress', 'n', 'dwelling'], ['tower', 'n', 'dwelling'],
    ['stair', 'n', 'dwelling'], ['gate', 'n', 'dwelling'], ['yard', 'n', 'dwelling'], ['courtyard', 'n', 'dwelling'], ['kitchen', 'n', 'dwelling'], ['storehouse', 'n', 'dwelling'],
    ['barn', 'n', 'dwelling'], ['stable', 'n', 'dwelling'], ['cellar', 'n', 'dwelling'], ['pillar', 'n', 'dwelling'], ['beam', 'n', 'dwelling'], ['brick', 'n', 'dwelling'],
    ['tile', 'n', 'dwelling'], ['chimney', 'n', 'dwelling'], ['threshold', 'n', 'dwelling'], ['shelter', 'n', 'dwelling'], ['camp', 'n', 'dwelling'], ['inn', 'n', 'dwelling'],
    ['harbour', 'n', 'dwelling'], ['square (town)', 'n', 'dwelling'], ['quarter (town)', 'n', 'dwelling'], ['ruin', 'n', 'dwelling'],
    // craft
    ['carpenter', 'n', 'craft'], ['mason', 'n', 'craft'], ['tailor', 'n', 'craft'], ['shoemaker', 'n', 'craft'], ['tanner', 'n', 'craft'], ['dye', 'n', 'craft'],
    ['paint', 'n', 'craft'], ['carve', 'v', 'craft'], ['weave', 'v', 'craft'], ['spin (thread)', 'v', 'craft'], ['forge', 'v', 'craft'], ['polish', 'v', 'craft'],
    ['bronze', 'n', 'craft'], ['tin', 'n', 'craft'], ['lead (metal)', 'n', 'craft'], ['steel', 'n', 'craft'], ['jewel', 'n', 'craft'], ['pearl', 'n', 'craft'],
    ['ring (jewellery)', 'n', 'craft'], ['necklace', 'n', 'craft'], ['statue', 'n', 'craft'], ['pottery', 'n', 'craft'], ['silk', 'n', 'craft'], ['linen', 'n', 'craft'],
    ['needlework', 'n', 'craft'], ['workshop', 'n', 'craft'], ['craftsman', 'n', 'craft'], ['ink', 'n', 'craft'], ['pen', 'n', 'craft'], ['page', 'n', 'craft'],
    ['scroll', 'n', 'craft'], ['map', 'n', 'craft'], ['seal (stamp)', 'n', 'craft'],
    // agriculture
    ['orchard', 'n', 'agriculture'], ['vineyard', 'n', 'agriculture'], ['pasture', 'n', 'agriculture'], ['meadow', 'n', 'agriculture'], ['furrow', 'n', 'agriculture'], ['irrigate', 'v', 'agriculture'],
    ['ditch', 'n', 'agriculture'], ['dam', 'n', 'agriculture'], ['manure', 'n', 'agriculture'], ['yoke', 'n', 'agriculture'], ['thresh', 'v', 'agriculture'], ['winnow', 'v', 'agriculture'],
    ['graze', 'v', 'agriculture'], ['milk (v)', 'v', 'agriculture'], ['shear', 'v', 'agriculture'], ['breed', 'v', 'agriculture'], ['plant (v)', 'v', 'agriculture'], ['water (v)', 'v', 'agriculture'],
    ['granary', 'n', 'agriculture'], ['crop', 'n', 'agriculture'], ['drought', 'n', 'agriculture'], ['famine', 'n', 'agriculture'], ['fallow', 'adj', 'agriculture'], ['livestock', 'n', 'agriculture'],
    ['fodder', 'n', 'agriculture'], ['terrace (field)', 'n', 'agriculture'],
    // nature
    ['ocean', 'n', 'nature'], ['bay', 'n', 'nature'], ['strait', 'n', 'nature'], ['peninsula', 'n', 'nature'], ['delta', 'n', 'nature'], ['waterfall', 'n', 'nature'],
    ['rapids', 'n', 'nature'], ['pond', 'n', 'nature'], ['mud', 'n', 'nature'], ['rock', 'n', 'nature'], ['pebble', 'n', 'nature'], ['boulder', 'n', 'nature'],
    ['gravel', 'n', 'nature'], ['soil', 'n', 'nature'], ['peak', 'n', 'nature'], ['ridge', 'n', 'nature'], ['slope', 'n', 'nature'], ['pass (mountain)', 'n', 'nature'],
    ['gorge', 'n', 'nature'], ['volcano', 'n', 'nature'], ['earthquake', 'n', 'nature'], ['tide', 'n', 'nature'], ['current (water)', 'n', 'nature'], ['foam', 'n', 'nature'],
    ['beach', 'n', 'nature'], ['shore', 'n', 'nature'], ['horizon', 'n', 'nature'], ['eclipse', 'n', 'nature'], ['comet', 'n', 'nature'], ['spark', 'n', 'nature'],
    ['flame', 'n', 'nature'], ['coal', 'n', 'nature'], ['marsh', 'n', 'nature'], ['oasis', 'n', 'nature'], ['glacier', 'n', 'nature'], ['reef', 'n', 'nature'],
    // weather
    ['breeze', 'n', 'weather'], ['gale', 'n', 'weather'], ['drizzle', 'n', 'weather'], ['rainbow', 'n', 'weather'], ['sunshine', 'n', 'weather'], ['shade', 'n', 'weather'],
    ['mist', 'n', 'weather'], ['weather', 'n', 'weather'], ['climate', 'n', 'weather'], ['rainy season', 'n', 'weather'], ['dry season', 'n', 'weather'], ['blizzard', 'n', 'weather'],
    ['thaw', 'v', 'weather'], ['clear (sky)', 'adj', 'weather'], ['cloudy', 'adj', 'weather'], ['humid', 'adj', 'weather'],
    // time
    ['century', 'n', 'time'], ['decade', 'n', 'time'], ['generation', 'n', 'time'], ['age (era)', 'n', 'time'], ['moment', 'n', 'time'], ['past', 'n', 'time'],
    ['future', 'n', 'time'], ['festival', 'n', 'time'], ['holiday', 'n', 'time'], ['calendar', 'n', 'time'], ['while', 'n', 'time'], ['later', 'adv', 'time'],
    ['recently', 'adv', 'time'], ['sometimes', 'adv', 'time'], ['seldom', 'adv', 'time'], ['forever', 'adv', 'time'], ['ancient', 'adj', 'time'], ['modern', 'adj', 'time'],
    ['last year', 'adv', 'time'], ['next year', 'adv', 'time'],
    // quantity
    ['twenty', 'num', 'quantity'], ['thirty', 'num', 'quantity'], ['forty', 'num', 'quantity'], ['fifty', 'num', 'quantity'], ['sixty', 'num', 'quantity'], ['seventy', 'num', 'quantity'],
    ['eighty', 'num', 'quantity'], ['ninety', 'num', 'quantity'], ['pair', 'n', 'quantity'], ['dozen', 'n', 'quantity'], ['third (fraction)', 'n', 'quantity'], ['quarter (fraction)', 'n', 'quantity'],
    ['double', 'adj', 'quantity'], ['most', 'quant', 'quantity'], ['several', 'quant', 'quantity'], ['amount', 'n', 'quantity'], ['measure', 'n', 'quantity'], ['weight', 'n', 'quantity'],
    // quality
    ['rough', 'adj', 'quality'], ['sticky', 'adj', 'quality'], ['tight', 'adj', 'quality'], ['loose', 'adj', 'quality'], ['steep', 'adj', 'quality'], ['flat', 'adj', 'quality'],
    ['hollow', 'adj', 'quality'], ['solid', 'adj', 'quality'], ['crooked', 'adj', 'quality'], ['broken', 'adj', 'quality'], ['fresh', 'adj', 'quality'], ['stale', 'adj', 'quality'],
    ['cheap', 'adj', 'quality'], ['expensive', 'adj', 'quality'], ['rare', 'adj', 'quality'], ['common', 'adj', 'quality'], ['strange', 'adj', 'quality'], ['famous', 'adj', 'quality'],
    ['honest', 'adj', 'quality'], ['cruel', 'adj', 'quality'], ['gentle', 'adj', 'quality'], ['lazy', 'adj', 'quality'], ['diligent', 'adj', 'quality'], ['generous', 'adj', 'quality'],
    ['greedy', 'adj', 'quality'], ['clever', 'adj', 'quality'], ['stupid', 'adj', 'quality'], ['calm', 'adj', 'quality'], ['wild', 'adj', 'quality'], ['tame', 'adj', 'quality'],
    ['secret', 'adj', 'quality'], ['naked', 'adj', 'quality'], ['blind', 'adj', 'quality'], ['deaf', 'adj', 'quality'], ['mute', 'adj', 'quality'], ['lame', 'adj', 'quality'],
    ['alive', 'adj', 'quality'], ['dead', 'adj', 'quality'], ['empty-handed', 'adj', 'quality'], ['busy', 'adj', 'quality'], ['useful', 'adj', 'quality'], ['useless', 'adj', 'quality'],
    ['noble (adj)', 'adj', 'quality'], ['humble', 'adj', 'quality'], ['fierce', 'adj', 'quality'], ['shy', 'adj', 'quality'], ['fat (adj)', 'adj', 'quality'], ['thin (body)', 'adj', 'quality'],
    // colour
    ['purple', 'adj', 'colour'], ['pink', 'adj', 'colour'], ['orange (colour)', 'adj', 'colour'], ['pale', 'adj', 'colour'], ['shiny', 'adj', 'colour'], ['spotted', 'adj', 'colour'],
    // action
    ['fold', 'v', 'action'], ['bend', 'v', 'action'], ['twist', 'v', 'action'], ['pour', 'v', 'action'], ['spill', 'v', 'action'], ['drip', 'v', 'action'],
    ['sweep', 'v', 'action'], ['scrub', 'v', 'action'], ['peel', 'v', 'action'], ['stir', 'v', 'action'], ['mix', 'v', 'action'], ['shake', 'v', 'action'],
    ['knock', 'v', 'action'], ['kick', 'v', 'action'], ['slap', 'v', 'action'], ['pinch', 'v', 'action'], ['grab', 'v', 'action'], ['catch', 'v', 'action'],
    ['drop', 'v', 'action'], ['lift', 'v', 'action'], ['hang', 'v', 'action'], ['lean', 'v', 'action'], ['press', 'v', 'action'], ['tear (rip)', 'v', 'action'],
    ['crush', 'v', 'action'], ['scatter', 'v', 'action'], ['gather', 'v', 'action'], ['collect', 'v', 'action'], ['pile', 'v', 'action'], ['wrap', 'v', 'action'],
    ['untie', 'v', 'action'], ['bury', 'v', 'action'], ['kindle', 'v', 'action'], ['extinguish', 'v', 'action'], ['destroy', 'v', 'action'], ['repair', 'v', 'action'],
    ['measure (v)', 'v', 'action'], ['weigh', 'v', 'action'], ['divide', 'v', 'action'], ['share', 'v', 'action'], ['borrow', 'v', 'action'], ['lend', 'v', 'action'],
    ['exchange', 'v', 'action'], ['hire', 'v', 'action'], ['punish', 'v', 'action'], ['forgive', 'v', 'action'], ['reward', 'v', 'action'], ['betray', 'v', 'action'],
    ['defend', 'v', 'action'], ['attack', 'v', 'action'], ['conquer', 'v', 'action'], ['surrender', 'v', 'action'], ['escape', 'v', 'action'], ['imprison', 'v', 'action'],
    ['release', 'v', 'action'], ['kneel', 'v', 'action'], ['bow (bend)', 'v', 'action'], ['embrace', 'v', 'action'], ['kiss', 'v', 'action'], ['prepare', 'v', 'action'],
    ['protect', 'v', 'action'], ['save (rescue)', 'v', 'action'], ['own', 'v', 'action'], ['belong', 'v', 'action'], ['allow', 'v', 'action'], ['forbid', 'v', 'action'],
    // motion
    ['wander', 'v', 'motion'], ['sail (v)', 'v', 'motion'], ['row (boat)', 'v', 'motion'], ['ride', 'v', 'motion'], ['drive (animals)', 'v', 'motion'], ['march', 'v', 'motion'],
    ['sink', 'v', 'motion'], ['drown', 'v', 'motion'], ['slip', 'v', 'motion'], ['roll', 'v', 'motion'], ['slide', 'v', 'motion'], ['hurry', 'v', 'motion'],
    ['approach', 'v', 'motion'], ['pass (by)', 'v', 'motion'], ['wade', 'v', 'motion'], ['dive', 'v', 'motion'], ['journey', 'n', 'motion'], ['step', 'n', 'motion'],
    // cognition
    ['doubt', 'v', 'cognition'], ['guess', 'v', 'cognition'], ['decide', 'v', 'cognition'], ['plan', 'v', 'cognition'], ['imagine', 'v', 'cognition'], ['wonder', 'v', 'cognition'],
    ['recognise', 'v', 'cognition'], ['notice', 'v', 'cognition'], ['ignore', 'v', 'cognition'], ['worry', 'v', 'cognition'], ['regret', 'v', 'cognition'], ['trust', 'v', 'cognition'],
    ['respect', 'v', 'cognition'], ['envy', 'n', 'cognition'], ['pity', 'n', 'cognition'], ['mercy', 'n', 'cognition'], ['wisdom', 'n', 'cognition'], ['knowledge', 'n', 'cognition'],
    ['reason', 'n', 'cognition'], ['opinion', 'n', 'cognition'], ['secret (n)', 'n', 'cognition'], ['mystery', 'n', 'cognition'], ['memory', 'n', 'cognition'], ['attention', 'n', 'cognition'],
    ['courage', 'n', 'cognition'], ['patience', 'n', 'cognition'], ['luck', 'n', 'cognition'], ['danger', 'n', 'cognition'], ['purpose', 'n', 'cognition'], ['habit', 'n', 'cognition'],
    // speech
    ['complain', 'v', 'speech'], ['argue', 'v', 'speech'], ['agree', 'v', 'speech'], ['refuse', 'v', 'speech'], ['deny', 'v', 'speech'], ['admit', 'v', 'speech'],
    ['warn', 'v', 'speech'], ['advise', 'v', 'speech'], ['command', 'v', 'speech'], ['invite', 'v', 'speech'], ['greet', 'v', 'speech'], ['joke', 'n', 'speech'],
    ['riddle', 'n', 'speech'], ['proverb', 'n', 'speech'], ['poem', 'n', 'speech'], ['poet', 'n', 'speech'], ['speech', 'n', 'speech'], ['gesture', 'n', 'speech'],
    ['rumour', 'n', 'speech'], ['insult', 'n', 'speech'], ['blame', 'v', 'speech'], ['apologise', 'v', 'speech'], ['explain', 'v', 'speech'], ['describe', 'v', 'speech'],
    ['announce', 'v', 'speech'], ['translate', 'v', 'speech'], ['sign (symbol)', 'n', 'speech'], ['letter (of alphabet)', 'n', 'speech'],
    // society
    ['citizen', 'n', 'society'], ['noble (n)', 'n', 'society'], ['peasant', 'n', 'society'], ['beggar', 'n', 'society'], ['prisoner', 'n', 'society'], ['prison', 'n', 'society'],
    ['ally', 'n', 'society'], ['rival', 'n', 'society'], ['envoy', 'n', 'society'], ['tax', 'n', 'society'], ['tribute', 'n', 'society'], ['treaty', 'n', 'society'],
    ['council', 'n', 'society'], ['assembly', 'n', 'society'], ['court (law)', 'n', 'society'], ['crime', 'n', 'society'], ['punishment', 'n', 'society'], ['wealth', 'n', 'society'],
    ['poverty', 'n', 'society'], ['inheritance', 'n', 'society'], ['wedding', 'n', 'society'], ['funeral', 'n', 'society'], ['ceremony', 'n', 'society'], ['host', 'n', 'society'],
    ['household', 'n', 'society'], ['capital (city)', 'n', 'society'], ['province', 'n', 'society'], ['empire', 'n', 'society'], ['kingdom', 'n', 'society'], ['guard (n)', 'n', 'society'],
    ['official', 'n', 'society'], ['emperor', 'n', 'society'], ['prince', 'n', 'society'], ['princess', 'n', 'society'], ['nation', 'n', 'society'], ['colony', 'n', 'society'],
    ['rebel', 'n', 'society'], ['rebellion', 'n', 'society'], ['exile', 'n', 'society'], ['vote', 'v', 'society'], ['freedom', 'n', 'society'], ['duty', 'n', 'society'],
    // kinship
    ['grandchild', 'n', 'kinship'], ['stepmother', 'n', 'kinship'], ['stepfather', 'n', 'kinship'], ['parent-in-law', 'n', 'kinship'], ['brother-in-law', 'n', 'kinship'], ['sister-in-law', 'n', 'kinship'],
    ['twin', 'n', 'kinship'], ['firstborn', 'n', 'kinship'], ['heir', 'n', 'kinship'], ['bride', 'n', 'kinship'], ['bridegroom', 'n', 'kinship'], ['relative', 'n', 'kinship'],
    ['divorce', 'v', 'kinship'], ['adopt', 'v', 'kinship'], ['widower', 'n', 'kinship'], ['parents', 'n', 'kinship'], ['offspring', 'n', 'kinship'], ['lineage', 'n', 'kinship'],
    // trade
    ['coin', 'n', 'trade'], ['wages', 'n', 'trade'], ['profit', 'n', 'trade'], ['loss', 'n', 'trade'], ['loan', 'n', 'trade'], ['shop', 'n', 'trade'],
    ['goods', 'n', 'trade'], ['cargo', 'n', 'trade'], ['bargain', 'v', 'trade'], ['cost', 'v', 'trade'], ['customer', 'n', 'trade'], ['rent', 'n', 'trade'],
    ['contract', 'n', 'trade'], ['owe', 'v', 'trade'], ['earn', 'v', 'trade'], ['spend', 'v', 'trade'], ['save (money)', 'v', 'trade'], ['waste', 'v', 'trade'],
    ['barter', 'v', 'trade'], ['caravan', 'n', 'trade'], ['port', 'n', 'trade'], ['warehouse', 'n', 'trade'], ['treasure', 'n', 'trade'], ['ransom', 'n', 'trade'],
    // religion
    ['pray', 'v', 'religion'], ['prayer', 'n', 'religion'], ['worship', 'v', 'religion'], ['faith', 'n', 'religion'], ['heaven', 'n', 'religion'], ['hell', 'n', 'religion'],
    ['demon', 'n', 'religion'], ['ghost', 'n', 'religion'], ['shrine', 'n', 'religion'], ['altar', 'n', 'religion'], ['idol', 'n', 'religion'], ['pilgrim', 'n', 'religion'],
    ['pilgrimage', 'n', 'religion'], ['saint', 'n', 'religion'], ['monk', 'n', 'religion'], ['prophet', 'n', 'religion'], ['ritual', 'n', 'religion'], ['offering', 'n', 'religion'],
    ['scripture', 'n', 'religion'], ['sin', 'n', 'religion'], ['virtue', 'n', 'religion'], ['oracle', 'n', 'religion'], ['witch', 'n', 'religion'], ['charm (amulet)', 'n', 'religion'],
    ['afterlife', 'n', 'religion'], ['heretic', 'n', 'religion'], ['convert', 'v', 'religion'], ['bless', 'v', 'religion'],
    // war
    ['battle', 'n', 'war'], ['siege', 'n', 'war'], ['helmet', 'n', 'war'], ['banner', 'n', 'war'], ['horseman', 'n', 'war'], ['raid', 'n', 'war'],
    ['ambush', 'n', 'war'], ['victory', 'n', 'war'], ['defeat', 'n', 'war'], ['general (n)', 'n', 'war'], ['troop', 'n', 'war'], ['fleet', 'n', 'war'],
    ['sling', 'n', 'war'], ['dagger', 'n', 'war'], ['club (weapon)', 'n', 'war'], ['scout', 'n', 'war'], ['spy', 'n', 'war'], ['retreat', 'v', 'war'],
    ['flag', 'n', 'war'], ['camp (army)', 'n', 'war'], ['wall (city)', 'n', 'war'], ['cannon', 'n', 'war'], ['gun', 'n', 'war'], ['gunpowder', 'n', 'war'],
    // perception
    ['look', 'v', 'perception'], ['watch', 'v', 'perception'], ['listen', 'v', 'perception'], ['touch', 'v', 'perception'], ['taste (v)', 'v', 'perception'], ['stare', 'v', 'perception'],
    ['sound', 'n', 'perception'], ['noise', 'n', 'perception'], ['silence', 'n', 'perception'], ['scent', 'n', 'perception'], ['flavour', 'n', 'perception'], ['glimpse', 'n', 'perception'],
    // space
    ['north', 'n', 'space'], ['south', 'n', 'space'], ['east', 'n', 'space'], ['west', 'n', 'space'], ['front', 'n', 'space'], ['surface', 'n', 'space'],
    ['distance', 'n', 'space'], ['direction', 'n', 'space'], ['region', 'n', 'space'], ['crossroads', 'n', 'space'], ['way (route)', 'n', 'space'], ['far side', 'n', 'space'],
    ['upstream', 'adv', 'space'], ['downstream', 'adv', 'space'], ['ahead', 'adv', 'space'], ['back (adv)', 'adv', 'space'],
    // the everyday words a translator meets (DJ, 31 Oct 2026: "expand the dictionary to like huge proportions"): the commonest
    // English words (wordfreq's 12,000) that no meaning above could say, as concepts of their own, grouped by domain
    // society
    ['government', 'n', 'society'], ['state (polity)', 'n', 'society'], ['group', 'n', 'society'], ['society', 'n', 'society'], ['community', 'n', 'society'], ['member', 'n', 'society'],
    ['public (n)', 'n', 'society'], ['public', 'adj', 'society'], ['official (adj)', 'adj', 'society'], ['office (post)', 'n', 'society'], ['authority', 'n', 'society'], ['policy', 'n', 'society'],
    ['politics', 'n', 'society'], ['power (rule)', 'n', 'society'], ['leader', 'n', 'society'], ['friendship', 'n', 'society'], ['marriage', 'n', 'society'], ['partner', 'n', 'society'],
    ['trial', 'n', 'society'], ['witness', 'n', 'society'], ['justice', 'n', 'society'], ['right (entitlement)', 'n', 'society'], ['order (command)', 'n', 'society'], ['rank', 'n', 'society'],
    ['title', 'n', 'society'], ['master', 'n', 'society'], ['union', 'n', 'society'], ['meeting', 'n', 'society'], ['agreement', 'n', 'society'], ['permission', 'n', 'society'],
    ['fame', 'n', 'society'], ['reputation', 'n', 'society'], ['tradition', 'n', 'society'], ['culture', 'n', 'society'], ['role', 'n', 'society'], ['foreign', 'adj', 'society'],
    ['national', 'adj', 'society'], ['private', 'adj', 'society'], ['personal', 'adj', 'society'], ['social', 'adj', 'society'], ['political', 'adj', 'society'], ['legal', 'adj', 'society'],
    ['royal', 'adj', 'society'], ['popular', 'adj', 'society'], ['represent', 'v', 'society'], ['celebrate', 'v', 'society'], ['deserve', 'v', 'society'], ['vote (n)', 'n', 'society'],
    ['campaign', 'n', 'society'], ['department', 'n', 'society'],
    // cognition
    ['order (arrangement)', 'n', 'cognition'], ['thought', 'n', 'cognition'], ['fact', 'n', 'cognition'], ['mistake', 'n', 'cognition'], ['problem', 'n', 'cognition'], ['cause', 'n', 'cognition'],
    ['effect', 'n', 'cognition'], ['result', 'n', 'cognition'], ['example', 'n', 'cognition'], ['experience', 'n', 'cognition'], ['history', 'n', 'cognition'], ['information', 'n', 'cognition'],
    ['skill', 'n', 'cognition'], ['study (n)', 'n', 'cognition'], ['lesson', 'n', 'cognition'], ['education', 'n', 'cognition'], ['learning', 'n', 'cognition'], ['hope (n)', 'n', 'cognition'],
    ['wish (n)', 'n', 'cognition'], ['fear (n)', 'n', 'cognition'], ['doubt (n)', 'n', 'cognition'], ['belief', 'n', 'cognition'], ['view (opinion)', 'n', 'cognition'], ['point (idea)', 'n', 'cognition'],
    ['sense (meaning)', 'n', 'cognition'], ['meaning', 'n', 'cognition'], ['interest', 'n', 'cognition'], ['plan (n)', 'n', 'cognition'], ['aim', 'n', 'cognition'], ['choice', 'n', 'cognition'],
    ['decision', 'n', 'cognition'], ['chance', 'n', 'cognition'], ['risk', 'n', 'cognition'], ['safety', 'n', 'cognition'], ['trouble', 'n', 'cognition'], ['difficulty', 'n', 'cognition'],
    ['success', 'n', 'cognition'], ['failure', 'n', 'cognition'], ['advantage', 'n', 'cognition'], ['benefit', 'n', 'cognition'], ['need (n)', 'n', 'cognition'], ['method', 'n', 'cognition'],
    ['kind (type)', 'n', 'cognition'], ['type', 'n', 'cognition'], ['case', 'n', 'cognition'], ['situation', 'n', 'cognition'], ['condition', 'n', 'cognition'], ['state (condition)', 'n', 'cognition'],
    ['matter', 'n', 'cognition'], ['issue', 'n', 'cognition'], ['subject', 'n', 'cognition'], ['detail', 'n', 'cognition'], ['system', 'n', 'cognition'], ['process', 'n', 'cognition'],
    ['dream (v)', 'v', 'cognition'], ['mental', 'adj', 'cognition'], ['interesting', 'adj', 'cognition'], ['boring', 'adj', 'cognition'], ['funny', 'adj', 'cognition'], ['lucky', 'adj', 'cognition'],
    ['surprised', 'adj', 'cognition'], ['worried', 'adj', 'cognition'], ['glad', 'adj', 'cognition'], ['sorry', 'adj', 'cognition'], ['mean', 'v', 'cognition'], ['care', 'v', 'cognition'],
    ['check', 'v', 'cognition'], ['miss (long for)', 'v', 'cognition'], ['prove', 'v', 'cognition'], ['assume', 'v', 'cognition'], ['compare', 'v', 'cognition'], ['discover', 'v', 'cognition'],
    ['enjoy', 'v', 'cognition'], ['prefer', 'v', 'cognition'], ['realise', 'v', 'cognition'], ['select', 'v', 'cognition'], ['suppose', 'v', 'cognition'], ['test', 'v', 'cognition'],
    ['research', 'n', 'cognition'],
    // trade
    ['owner', 'n', 'trade'], ['worker', 'n', 'trade'], ['employer', 'n', 'trade'], ['job', 'n', 'trade'], ['business', 'n', 'trade'], ['salary', 'n', 'trade'],
    ['sale', 'n', 'trade'], ['deal', 'n', 'trade'], ['trade (n)', 'n', 'trade'], ['industry', 'n', 'trade'], ['production', 'n', 'trade'], ['product', 'n', 'trade'],
    ['service', 'n', 'trade'], ['supply', 'n', 'trade'], ['demand', 'n', 'trade'], ['value', 'n', 'trade'], ['account', 'n', 'trade'], ['budget', 'n', 'trade'],
    ['fund', 'n', 'trade'], ['property', 'n', 'trade'], ['estate', 'n', 'trade'], ['rent (v)', 'v', 'trade'], ['afford', 'v', 'trade'], ['invest', 'v', 'trade'],
    ['supply (v)', 'v', 'trade'], ['deliver', 'v', 'trade'], ['order (v)', 'v', 'trade'], ['offer', 'v', 'trade'], ['offer (n)', 'n', 'trade'], ['sailor', 'n', 'trade'],
    ['driver', 'n', 'trade'],
    // action
    ['use (n)', 'n', 'action'], ['sport', 'n', 'action'], ['happen', 'v', 'action'], ['continue', 'v', 'action'], ['cause (v)', 'v', 'action'], ['include', 'v', 'action'],
    ['set', 'v', 'action'], ['deal (v)', 'v', 'action'], ['miss (fail to hit)', 'v', 'action'], ['join', 'v', 'action'], ['spread', 'v', 'action'], ['improve', 'v', 'action'],
    ['prevent', 'v', 'action'], ['avoid', 'v', 'action'], ['remain', 'v', 'action'], ['reduce', 'v', 'action'], ['increase', 'v', 'action'], ['replace', 'v', 'action'],
    ['achieve', 'v', 'action'], ['attend', 'v', 'action'], ['complete', 'v', 'action'], ['contain', 'v', 'action'], ['depend', 'v', 'action'], ['develop', 'v', 'action'],
    ['fail', 'v', 'action'], ['fit', 'v', 'action'], ['force', 'v', 'action'], ['manage', 'v', 'action'], ['pick', 'v', 'action'], ['provide', 'v', 'action'],
    ['receive', 'v', 'action'], ['relax', 'v', 'action'], ['require', 'v', 'action'], ['search', 'v', 'action'], ['support', 'v', 'action'], ['treat', 'v', 'action'],
    ['let', 'v', 'action'], ['start', 'v', 'action'],
    // quantity
    ['level', 'n', 'quantity'], ['size', 'n', 'quantity'], ['total', 'n', 'quantity'], ['rest (remainder)', 'n', 'quantity'], ['bit', 'n', 'quantity'], ['lot (many)', 'n', 'quantity'],
    ['couple', 'n', 'quantity'], ['million', 'num', 'quantity'], ['billion', 'num', 'quantity'], ['zero', 'num', 'quantity'], ['second (ordinal)', 'adj', 'quantity'], ['third', 'adj', 'quantity'],
    ['fourth', 'adj', 'quantity'], ['fifth', 'adj', 'quantity'], ['next', 'adj', 'quantity'], ['almost', 'adv', 'quantity'], ['nearly', 'adv', 'quantity'], ['quite', 'adv', 'quantity'],
    ['rather', 'adv', 'quantity'], ['especially', 'adv', 'quantity'],
    // quality
    ['quality', 'n', 'quality'], ['shape', 'n', 'quality'], ['form (shape)', 'n', 'quality'], ['possible', 'adj', 'quality'], ['impossible', 'adj', 'quality'], ['able', 'adj', 'quality'],
    ['available', 'adj', 'quality'], ['necessary', 'adj', 'quality'], ['simple', 'adj', 'quality'], ['certain', 'adj', 'quality'], ['sure', 'adj', 'quality'], ['real', 'adj', 'quality'],
    ['wrong', 'adj', 'quality'], ['fair', 'adj', 'quality'], ['proper', 'adj', 'quality'], ['normal', 'adj', 'quality'], ['usual', 'adj', 'quality'], ['special', 'adj', 'quality'],
    ['general', 'adj', 'quality'], ['main', 'adj', 'quality'], ['similar', 'adj', 'quality'], ['entire', 'adj', 'quality'], ['single', 'adj', 'quality'], ['final', 'adj', 'quality'],
    ['total', 'adj', 'quality'], ['serious', 'adj', 'quality'], ['nice', 'adj', 'quality'], ['pleasant', 'adj', 'quality'], ['terrible', 'adj', 'quality'], ['perfect', 'adj', 'quality'],
    ['excellent', 'adj', 'quality'],
    // time
    ['minute', 'n', 'time'], ['second (time)', 'n', 'time'], ['weekend', 'n', 'time'], ['afternoon', 'n', 'time'], ['tonight', 'adv', 'time'], ['period', 'n', 'time'],
    ['birthday', 'n', 'time'], ['start', 'n', 'time'], ['beginning', 'n', 'time'], ['recent', 'adj', 'time'], ['former', 'adj', 'time'], ['ago', 'adv', 'time'],
    ['usually', 'adv', 'time'], ['suddenly', 'adv', 'time'], ['finally', 'adv', 'time'], ['once', 'adv', 'time'], ['traditional', 'adj', 'time'],
    // space
    ['together', 'adv', 'space'], ['away', 'adv', 'space'], ['abroad', 'adv', 'space'], ['everywhere', 'adv', 'space'], ['somewhere', 'adv', 'space'], ['anywhere', 'adv', 'space'],
    ['nowhere', 'adv', 'space'], ['area', 'n', 'space'], ['space', 'n', 'space'], ['centre', 'n', 'space'], ['line', 'n', 'space'], ['point (place)', 'n', 'space'],
    ['circle', 'n', 'space'], ['local', 'adj', 'space'], ['inner', 'adj', 'space'], ['outer', 'adj', 'space'], ['upper', 'adj', 'space'], ['lower', 'adj', 'space'],
    ['central', 'adj', 'space'], ['northern', 'adj', 'space'], ['southern', 'adj', 'space'], ['eastern', 'adj', 'space'], ['western', 'adj', 'space'],
    // grammar
    ['instead', 'adv', 'grammar'], ['even', 'adv', 'grammar'], ['however', 'adv', 'grammar'], ['exist', 'v', 'grammar'], ['without', 'adp', 'grammar'], ['like (as)', 'adp', 'grammar'],
    ['except', 'adp', 'grammar'], ['despite', 'adp', 'grammar'], ['instead of', 'adp', 'grammar'], ['until', 'conj', 'grammar'], ['although', 'conj', 'grammar'], ['unless', 'conj', 'grammar'],
    // person
    ['adult', 'n', 'person'], ['youth', 'n', 'person'], ['hero', 'n', 'person'], ['fool', 'n', 'person'], ['nurse', 'n', 'person'], ['patient', 'n', 'person'],
    ['human', 'adj', 'person'], ['dear', 'adj', 'person'],
    // craft
    ['artist', 'n', 'craft'], ['writer', 'n', 'craft'], ['dancer', 'n', 'craft'], ['material', 'n', 'craft'], ['painting', 'n', 'craft'], ['image', 'n', 'craft'],
    ['card', 'n', 'craft'], ['clothes', 'n', 'craft'], ['dress', 'n', 'craft'], ['coat', 'n', 'craft'], ['shirt', 'n', 'craft'], ['hat', 'n', 'craft'],
    ['metal', 'n', 'craft'], ['wear', 'v', 'craft'], ['draw', 'v', 'craft'], ['produce', 'v', 'craft'],
    // body
    ['health', 'n', 'body'], ['illness', 'n', 'body'], ['disease', 'n', 'body'], ['injury', 'n', 'body'], ['cure', 'n', 'body'], ['birth', 'n', 'body'],
    ['sleep (n)', 'n', 'body'], ['smile', 'v', 'body'], ['laugh (n)', 'n', 'body'], ['physical', 'adj', 'body'], ['healthy', 'adj', 'body'], ['ill', 'adj', 'body'],
    ['hurt', 'v', 'body'], ['survive', 'v', 'body'], ['suffer', 'v', 'body'], ['cry', 'v', 'body'],
    // speech
    ['cry (shout)', 'n', 'speech'], ['note', 'n', 'speech'], ['list', 'n', 'speech'], ['polite', 'adj', 'speech'], ['rude', 'adj', 'speech'], ['suggest', 'v', 'speech'],
    ['express', 'v', 'speech'], ['mention', 'v', 'speech'], ['publish', 'v', 'speech'], ['record', 'v', 'speech'], ['report', 'v', 'speech'], ['reveal', 'v', 'speech'],
    ['thank', 'v', 'speech'], ['discuss', 'v', 'speech'], ['order (command)', 'v', 'speech'], ['welcome', 'v', 'speech'], ['report (n)', 'n', 'speech'], ['article', 'n', 'speech'],
    // dwelling
    ['shelf', 'n', 'dwelling'], ['building', 'n', 'dwelling'], ['office (room)', 'n', 'dwelling'], ['station', 'n', 'dwelling'], ['park', 'n', 'dwelling'], ['settle', 'v', 'dwelling'],
    // religion
    ['church', 'n', 'religion'],
    // nature
    ['dark (n)', 'n', 'nature'], ['air', 'n', 'nature'], ['ground', 'n', 'nature'], ['nature', 'n', 'nature'], ['natural', 'adj', 'nature'],
    // weather
    ['cold (n)', 'n', 'weather'],
    // tool
    ['object', 'n', 'tool'], ['toy', 'n', 'tool'], ['ball', 'n', 'tool'], ['bottle', 'n', 'tool'], ['screen', 'n', 'tool'],
    // food
    ['dinner', 'n', 'food'], ['lunch', 'n', 'food'], ['vegetable', 'n', 'food'], ['feed', 'v', 'food'],
    // war
    ['military', 'adj', 'war'], ['shoot', 'v', 'war'],
    // motion
    ['visit', 'v', 'motion'], ['reach', 'v', 'motion'],
    // perception
    ['appear', 'v', 'perception'], ['disappear', 'v', 'perception'],
    // and a second wave the same night: the 1,500th to 6,000th commonest English words with no meaning yet (people at their trades,
    // the feelings, the house and its things, the senses and measures)
    // space
    ['apart', 'adv', 'space'], ['opposite', 'adj', 'space'], ['broad', 'adj', 'space'], ['tall', 'adj', 'space'], ['square', 'adj', 'space'],
    // cognition
    ['aware', 'adj', 'cognition'], ['familiar', 'adj', 'cognition'], ['desperate', 'adj', 'cognition'], ['jealous', 'adj', 'cognition'], ['nervous', 'adj', 'cognition'], ['lonely', 'adj', 'cognition'],
    ['scholar', 'n', 'cognition'], ['scientist', 'n', 'cognition'], ['surprise', 'n', 'cognition'], ['comfort', 'n', 'cognition'], ['pride', 'n', 'cognition'], ['mood', 'n', 'cognition'],
    ['shock', 'n', 'cognition'], ['sadness', 'n', 'cognition'], ['happiness', 'n', 'cognition'], ['love (n)', 'n', 'cognition'], ['hate (n)', 'n', 'cognition'], ['guilt', 'n', 'cognition'],
    ['fortune', 'n', 'cognition'], ['trick', 'n', 'cognition'], ['puzzle', 'n', 'cognition'], ['clue', 'n', 'cognition'], ['proof', 'n', 'cognition'], ['evidence', 'n', 'cognition'],
    ['surprise (v)', 'v', 'cognition'], ['pretend', 'v', 'cognition'], ['investigate', 'v', 'cognition'], ['dare', 'v', 'cognition'],
    // quality
    ['friendly', 'adj', 'quality'], ['helpful', 'adj', 'quality'], ['hidden', 'adj', 'quality'], ['steady', 'adj', 'quality'], ['intense', 'adj', 'quality'], ['quick', 'adj', 'quality'],
    ['beauty', 'n', 'quality'],
    // trade
    ['precious', 'adj', 'trade'], ['seller', 'n', 'trade'], ['buyer', 'n', 'trade'], ['ticket', 'n', 'trade'],
    // craft
    ['creative', 'adj', 'craft'], ['miner', 'n', 'craft'], ['painter', 'n', 'craft'], ['musician', 'n', 'craft'], ['poetry', 'n', 'craft'], ['novel', 'n', 'craft'],
    ['dance (n)', 'n', 'craft'], ['theatre', 'n', 'craft'], ['jacket', 'n', 'craft'], ['boot', 'n', 'craft'], ['uniform', 'n', 'craft'], ['glove', 'n', 'craft'],
    ['pocket', 'n', 'craft'], ['button', 'n', 'craft'], ['string', 'n', 'craft'], ['sheet', 'n', 'craft'], ['diamond', 'n', 'craft'],
    // body
    ['asleep', 'adj', 'body'], ['awake', 'adj', 'body'], ['shiver', 'v', 'body'], ['blink', 'v', 'body'], ['nod', 'v', 'body'], ['point', 'v', 'body'],
    ['whistle', 'v', 'body'],
    // weather
    ['frozen', 'adj', 'weather'],
    // nature
    ['liquid', 'adj', 'nature'], ['acid', 'n', 'nature'], ['steam', 'n', 'nature'],
    // quantity
    ['huge', 'adj', 'quantity'], ['tiny', 'adj', 'quantity'], ['height', 'n', 'quantity'], ['depth', 'n', 'quantity'], ['width', 'n', 'quantity'], ['length', 'n', 'quantity'],
    ['speed', 'n', 'quantity'],
    // time
    ['sudden', 'adj', 'time'], ['regular', 'adj', 'time'], ['childhood', 'n', 'time'], ['old age', 'n', 'time'],
    // food
    ['salty', 'adj', 'food'], ['delicious', 'adj', 'food'], ['baker', 'n', 'food'], ['butcher', 'n', 'food'], ['pie', 'n', 'food'],
    // society
    ['visitor', 'n', 'society'], ['audience', 'n', 'society'], ['victim', 'n', 'society'], ['lawyer', 'n', 'society'], ['mayor', 'n', 'society'], ['officer', 'n', 'society'],
    ['clerk', 'n', 'society'], ['party', 'n', 'society'], ['crown', 'n', 'society'], ['rally', 'v', 'society'], ['govern', 'v', 'society'], ['elect', 'v', 'society'],
    ['arrest', 'v', 'society'], ['judge (v)', 'v', 'society'], ['accuse', 'v', 'society'],
    // war
    ['knight', 'n', 'war'],
    // person
    ['genius', 'n', 'person'], ['expert', 'n', 'person'], ['beginner', 'n', 'person'],
    // motion
    ['traveller', 'n', 'motion'], ['passenger', 'n', 'motion'], ['explore', 'v', 'motion'], ['swing', 'v', 'motion'],
    // kinship
    ['niece', 'n', 'kinship'], ['grandparent', 'n', 'kinship'], ['foster', 'v', 'kinship'],
    // action
    ['race', 'n', 'action'], ['prize', 'n', 'action'], ['ease', 'v', 'action'], ['commit', 'v', 'action'], ['punch', 'v', 'action'], ['blast', 'v', 'action'],
    ['bang', 'v', 'action'], ['smash', 'v', 'action'], ['crack', 'v', 'action'], ['burst', 'v', 'action'], ['ring (v)', 'v', 'action'], ['rescue', 'v', 'action'],
    // speech
    ['explanation', 'n', 'speech'], ['description', 'n', 'speech'], ['argument', 'n', 'speech'], ['discussion', 'n', 'speech'], ['conversation', 'n', 'speech'], ['sentence', 'n', 'speech'],
    ['phrase', 'n', 'speech'], ['spelling', 'n', 'speech'], ['grammar', 'n', 'speech'], ['envelope', 'n', 'speech'], ['stamp', 'n', 'speech'], ['define', 'v', 'speech'],
    ['edit', 'v', 'speech'], ['scream', 'v', 'speech'], ['mutter', 'v', 'speech'], ['threaten', 'v', 'speech'], ['beg', 'v', 'speech'], ['confess', 'v', 'speech'],
    // perception
    ['sight', 'n', 'perception'], ['smell (n)', 'n', 'perception'], ['touch (n)', 'n', 'perception'],
    // dwelling
    ['blanket', 'n', 'dwelling'], ['pillow', 'n', 'dwelling'], ['bench', 'n', 'dwelling'], ['bath', 'n', 'dwelling'], ['toilet', 'n', 'dwelling'], ['bathroom', 'n', 'dwelling'],
    ['bedroom', 'n', 'dwelling'], ['stairs', 'n', 'dwelling'], ['ceiling', 'n', 'dwelling'], ['oven', 'n', 'dwelling'],
    // tool
    ['bell', 'n', 'tool'], ['scissors', 'n', 'tool'], ['pan', 'n', 'tool'],
    // and a third wave (DJ, 31 Oct 2026, "Yes, add the wave"): the words of the Andah wiki itself that no meaning could say, its
    // countries' censuses, economies and governments, their lands and their wars, the tournaments' qualifiers and bids
    // society
    ['census', 'n', 'society'], ['population', 'n', 'society'], ['inhabitant', 'n', 'society'], ['settler', 'n', 'society'], ['homeland', 'n', 'society'], ['territory', 'n', 'society'],
    ['frontier', 'n', 'society'], ['countryside', 'n', 'society'], ['rural', 'adj', 'society'], ['urban', 'adj', 'society'], ['municipal', 'adj', 'society'], ['provincial', 'adj', 'society'],
    ['metropolitan', 'adj', 'society'], ['governor', 'n', 'society'], ['administration', 'n', 'society'], ['administrative', 'adj', 'society'], ['legislative', 'adj', 'society'], ['presidential', 'adj', 'society'],
    ['diplomacy', 'n', 'society'], ['diplomat', 'n', 'society'], ['diplomatic', 'adj', 'society'], ['democratic', 'adj', 'society'], ['dictator', 'n', 'society'], ['dictatorship', 'n', 'society'],
    ['coup', 'n', 'society'], ['revolution', 'n', 'society'], ['uprising', 'n', 'society'], ['riot', 'n', 'society'], ['protest (n)', 'n', 'society'], ['protest', 'v', 'society'],
    ['referendum', 'n', 'society'], ['candidate', 'n', 'society'], ['membership', 'n', 'society'], ['representative', 'n', 'society'], ['delegate', 'n', 'society'], ['politician', 'n', 'society'],
    ['councillor', 'n', 'society'], ['jurisdiction', 'n', 'society'], ['succession', 'n', 'society'], ['successor', 'n', 'society'], ['predecessor', 'n', 'society'], ['corruption', 'n', 'society'],
    ['corrupt', 'adj', 'society'], ['persecution', 'n', 'society'], ['genocide', 'n', 'society'], ['massacre', 'n', 'society'], ['neutrality', 'n', 'society'], ['neutral', 'adj', 'society'],
    ['independence', 'n', 'society'], ['sovereignty', 'n', 'society'], ['protectorate', 'n', 'society'], ['dominion', 'n', 'society'], ['vassal', 'n', 'society'], ['colonialism', 'n', 'society'],
    ['partnership', 'n', 'society'], ['sponsor', 'n', 'society'], ['recognition', 'n', 'society'], ['regulation', 'n', 'society'], ['regulate', 'v', 'society'], ['abolish', 'v', 'society'],
    ['equality', 'n', 'society'], ['inequality', 'n', 'society'], ['unequal', 'adj', 'society'], ['ethnic', 'adj', 'society'], ['indigenous', 'adj', 'society'], ['nomad', 'n', 'society'],
    ['nomadic', 'adj', 'society'], ['migration', 'n', 'society'], ['migrate', 'v', 'society'], ['migrant', 'n', 'society'], ['immigration', 'n', 'society'], ['diaspora', 'n', 'society'],
    ['minority', 'n', 'society'], ['majority', 'n', 'society'], ['imperial', 'adj', 'society'], ['secular', 'adj', 'society'], ['liberal', 'adj', 'society'], ['socialist', 'adj', 'society'],
    ['communist', 'adj', 'society'], ['nationalist', 'adj', 'society'], ['authoritarian', 'adj', 'society'], ['federal', 'adj', 'society'], ['international', 'adj', 'society'], ['global', 'adj', 'society'],
    ['gender', 'n', 'society'], ['terrorist', 'n', 'society'], ['insurgency', 'n', 'society'], ['mob', 'n', 'society'], ['conflict', 'n', 'society'], ['cooperation', 'n', 'society'],
    ['unrest', 'n', 'society'],
    // trade
    ['economy', 'n', 'trade'], ['economic', 'adj', 'trade'], ['agriculture', 'n', 'trade'], ['mining', 'n', 'trade'], ['mine (pit)', 'n', 'trade'], ['refine', 'v', 'trade'],
    ['refinery', 'n', 'trade'], ['extract', 'v', 'trade'], ['export', 'v', 'trade'], ['export (n)', 'n', 'trade'], ['import', 'v', 'trade'], ['import (n)', 'n', 'trade'],
    ['finance', 'n', 'trade'], ['financial', 'adj', 'trade'], ['surplus', 'n', 'trade'], ['deficit', 'n', 'trade'], ['subsidy', 'n', 'trade'], ['wage', 'n', 'trade'],
    ['income', 'n', 'trade'], ['growth', 'n', 'trade'], ['decline', 'n', 'trade'], ['crisis', 'n', 'trade'], ['boom', 'n', 'trade'], ['prosperity', 'n', 'trade'],
    ['prosperous', 'adj', 'trade'], ['competition', 'n', 'trade'], ['competitive', 'adj', 'trade'], ['compete', 'v', 'trade'], ['monopoly', 'n', 'trade'], ['consumption', 'n', 'trade'],
    ['shortage', 'n', 'trade'], ['abundance', 'n', 'trade'], ['abundant', 'adj', 'trade'], ['distribution', 'n', 'trade'], ['ownership', 'n', 'trade'], ['shipbuilding', 'n', 'trade'],
    ['foundry', 'n', 'trade'],
    // quantity
    ['percent', 'n', 'quantity'], ['trillion', 'num', 'quantity'], ['gross', 'adj', 'quantity'], ['nominal', 'adj', 'quantity'], ['density', 'n', 'quantity'], ['dense', 'adj', 'quantity'],
    ['sparse', 'adj', 'quantity'], ['volume', 'n', 'quantity'], ['mass', 'n', 'quantity'], ['radius', 'n', 'quantity'], ['index', 'n', 'quantity'], ['minimum', 'n', 'quantity'],
    ['maximum', 'n', 'quantity'], ['range', 'n', 'quantity'], ['extent', 'n', 'quantity'], ['proportion', 'n', 'quantity'], ['rate', 'n', 'quantity'], ['quantity', 'n', 'quantity'],
    ['statistic', 'n', 'quantity'],
    // cognition
    ['difference', 'n', 'cognition'], ['differ', 'v', 'cognition'], ['contrast', 'n', 'cognition'], ['comparison', 'n', 'cognition'], ['character (nature)', 'n', 'cognition'], ['characteristic', 'n', 'cognition'],
    ['aspect', 'n', 'cognition'], ['feature', 'n', 'cognition'], ['stability', 'n', 'cognition'], ['instability', 'n', 'cognition'], ['presence', 'n', 'cognition'], ['absence', 'n', 'cognition'],
    ['emphasis', 'n', 'cognition'], ['context', 'n', 'cognition'], ['classification', 'n', 'cognition'], ['category', 'n', 'cognition'], ['framework', 'n', 'cognition'], ['structure', 'n', 'cognition'],
    ['assessment', 'n', 'cognition'], ['innovation', 'n', 'cognition'], ['merit', 'n', 'cognition'], ['ideal', 'n', 'cognition'], ['ideology', 'n', 'cognition'], ['geography', 'n', 'cognition'],
    ['geographical', 'adj', 'cognition'], ['scientific', 'adj', 'cognition'], ['technical', 'adj', 'cognition'], ['linguistic', 'adj', 'cognition'], ['deliberate', 'adj', 'cognition'],
    // quality
    ['stable (steady)', 'adj', 'quality'], ['efficiency', 'n', 'quality'], ['efficient', 'adj', 'quality'], ['sustainable', 'adj', 'quality'], ['transparent', 'adj', 'quality'], ['distinctive', 'adj', 'quality'],
    ['comparable', 'adj', 'quality'], ['dependent', 'adj', 'quality'], ['independent', 'adj', 'quality'], ['related', 'adj', 'quality'], ['fundamental', 'adj', 'quality'], ['legitimate', 'adj', 'quality'],
    ['radical', 'adj', 'quality'], ['artificial', 'adj', 'quality'], ['automatic', 'adj', 'quality'], ['notable', 'adj', 'quality'], ['predominant', 'adj', 'quality'], ['widespread', 'adj', 'quality'],
    ['vulnerable', 'adj', 'quality'], ['uncertain', 'adj', 'quality'], ['viable', 'adj', 'quality'], ['ethical', 'adj', 'quality'], ['irregular', 'adj', 'quality'], ['unprecedented', 'adj', 'quality'],
    // time
    ['era', 'n', 'time'], ['antiquity', 'n', 'time'], ['aftermath', 'n', 'time'], ['interval', 'n', 'time'], ['deadline', 'n', 'time'], ['contemporary', 'adj', 'time'],
    ['consecutive', 'adj', 'time'], ['preliminary', 'adj', 'time'], ['inaugural', 'adj', 'time'], ['eventual', 'adj', 'time'], ['ongoing', 'adj', 'time'], ['recurring', 'adj', 'time'],
    // nature
    ['mineral', 'n', 'nature'], ['deposit', 'n', 'nature'], ['fossil', 'n', 'nature'], ['limestone', 'n', 'nature'], ['chalk', 'n', 'nature'], ['vegetation', 'n', 'nature'],
    ['habitat', 'n', 'nature'], ['endemic', 'adj', 'nature'], ['terrestrial', 'adj', 'nature'], ['maritime', 'adj', 'nature'], ['inland', 'adj', 'nature'], ['landlocked', 'adj', 'nature'],
    ['offshore', 'adj', 'nature'], ['savanna', 'n', 'nature'], ['tundra', 'n', 'nature'], ['wetland', 'n', 'nature'], ['grassland', 'n', 'nature'], ['continent', 'n', 'nature'],
    ['equator', 'n', 'nature'], ['latitude', 'n', 'nature'], ['pollution', 'n', 'nature'], ['erosion', 'n', 'nature'], ['emission', 'n', 'nature'], ['eruption', 'n', 'nature'],
    ['erupt', 'v', 'nature'], ['volcanic', 'adj', 'nature'], ['canal', 'n', 'nature'], ['channel', 'n', 'nature'], ['chemical', 'adj', 'nature'], ['chemical (n)', 'n', 'nature'],
    // weather
    ['temperate', 'adj', 'weather'], ['tropical', 'adj', 'weather'], ['arid', 'adj', 'weather'], ['monsoon', 'n', 'weather'], ['moisture', 'n', 'weather'],
    // war
    ['bomb', 'n', 'war'], ['explosion', 'n', 'war'], ['explode', 'v', 'war'], ['nuclear', 'adj', 'war'], ['invasion', 'n', 'war'], ['invade', 'v', 'war'],
    ['occupation (military)', 'n', 'war'], ['armistice', 'n', 'war'], ['guerrilla', 'n', 'war'], ['casualty', 'n', 'war'], ['conscription', 'n', 'war'], ['defence', 'n', 'war'],
    ['defensive', 'adj', 'war'], ['tactic', 'n', 'war'], ['tactical', 'adj', 'war'], ['deterrent', 'n', 'war'], ['battlefield', 'n', 'war'], ['execute', 'v', 'war'],
    ['execution', 'n', 'war'], ['naval', 'adj', 'war'],
    // action: the tournaments
    ['qualification', 'n', 'action'], ['qualify', 'v', 'action'], ['bid', 'n', 'action'], ['bid (v)', 'v', 'action'], ['rivalry', 'n', 'action'], ['substitute', 'n', 'action'],
    ['substitute (v)', 'v', 'action'], ['elimination', 'n', 'action'], ['eliminate', 'v', 'action'], ['equalise', 'v', 'action'], ['unbeaten', 'adj', 'action'], ['consolation', 'n', 'action'],
    // speech
    ['accent', 'n', 'speech'], ['writing', 'n', 'speech'], ['literacy', 'n', 'speech'], ['literate', 'adj', 'speech'], ['publication', 'n', 'speech'], ['archive', 'n', 'speech'],
    ['bilingual', 'adj', 'speech'], ['translation', 'n', 'speech'], ['complaint', 'n', 'speech'], ['propaganda', 'n', 'speech'],
    // religion
    ['cathedral', 'n', 'religion'], ['chapel', 'n', 'religion'], ['pagan', 'adj', 'religion'],
    // dwelling
    ['monument', 'n', 'dwelling'], ['dome', 'n', 'dwelling'], ['suburb', 'n', 'dwelling'], ['outskirts', 'n', 'dwelling'], ['pavement', 'n', 'dwelling'], ['tunnel', 'n', 'dwelling'],
    ['dock', 'n', 'dwelling'], ['platform', 'n', 'dwelling'], ['slum', 'n', 'dwelling'],
    // food
    ['cuisine', 'n', 'food'], ['pastry', 'n', 'food'], ['dessert', 'n', 'food'], ['dumpling', 'n', 'food'], ['dish (food)', 'n', 'food'],
    // body
    ['medical', 'adj', 'body'], ['chronic', 'adj', 'body'], ['sanitation', 'n', 'body'], ['mortality', 'n', 'body'], ['nutrition', 'n', 'body'],
    // a fourth wave (DJ, 22 Dec 2026)
    // the everyday verbs no dictionary had (DJ, 22 Dec 2026, yes to the missing words): the work of the hands
    ['work (v)', 'v', 'action'], ['sharpen', 'v', 'action'], ['knit', 'v', 'action'], ['stitch', 'v', 'action'], ['loosen', 'v', 'action'], ['fasten', 'v', 'action'],
    ['undress', 'v', 'action'], ['dress (v)', 'v', 'action'], ['bathe', 'v', 'action'], ['rinse', 'v', 'action'], ['sketch', 'v', 'action'], ['copy', 'v', 'action'],
    ['erase', 'v', 'action'], ['postpone', 'v', 'action'], ['delay', 'v', 'action'], ['cancel', 'v', 'action'], ['hesitate', 'v', 'action'], ['risk (v)', 'v', 'action'],
    ['succeed', 'v', 'action'], ['arrange', 'v', 'action'], ['fetch', 'v', 'action'], ['remove', 'v', 'action'], ['insert', 'v', 'action'], ['attach', 'v', 'action'],
    ['stretch', 'v', 'action'], ['tickle', 'v', 'action'], ['poke', 'v', 'action'], ['pierce', 'v', 'action'], ['chop', 'v', 'action'], ['collapse', 'v', 'action'],
    ['crumble', 'v', 'action'], ['shatter', 'v', 'action'], ['collide', 'v', 'action'], ['trip', 'v', 'action'], ['stumble', 'v', 'action'], ['creep', 'v', 'action'],
    ['limp', 'v', 'action'], ['stroll', 'v', 'action'], ['hop', 'v', 'action'], ['skip', 'v', 'action'], ['leap', 'v', 'action'], ['snore', 'v', 'action'],
    ['doze', 'v', 'action'], ['tremble', 'v', 'action'], ['sweat (v)', 'v', 'action'], ['blush', 'v', 'action'], ['faint', 'v', 'action'], ['hiccup', 'v', 'action'],
    ['belch', 'v', 'action'], ['sniff', 'v', 'action'], ['wink', 'v', 'action'], ['frown', 'v', 'action'], ['wave (v)', 'v', 'action'], ['clap', 'v', 'action'],
    ['trap (v)', 'v', 'action'], ['fish (v)', 'v', 'action'], ['accompany', 'v', 'action'], ['cheat', 'v', 'action'], ['resist', 'v', 'action'], ['cooperate', 'v', 'action'],
    ['repay', 'v', 'action'],
    // the voice
    ['hum', 'v', 'speech'], ['mumble', 'v', 'speech'], ['groan', 'v', 'speech'], ['sigh', 'v', 'speech'], ['sob', 'v', 'speech'], ['giggle', 'v', 'speech'],
    ['grin', 'v', 'speech'], ['stammer', 'v', 'speech'], ['gossip (v)', 'v', 'speech'], ['boast', 'v', 'speech'], ['flatter', 'v', 'speech'], ['tease', 'v', 'speech'],
    ['mock', 'v', 'speech'], ['scold', 'v', 'speech'], ['curse (v)', 'v', 'speech'], ['persuade', 'v', 'speech'], ['urge', 'v', 'speech'], ['demand (v)', 'v', 'speech'],
    ['insist', 'v', 'speech'], ['propose', 'v', 'speech'], ['interrupt', 'v', 'speech'], ['reply', 'v', 'speech'], ['congratulate', 'v', 'speech'], ['quarrel (v)', 'v', 'speech'],
    ['swear (oath)', 'v', 'speech'],
    // the mind
    ['calculate', 'v', 'cognition'], ['confuse', 'v', 'cognition'], ['expect', 'v', 'cognition'], ['despise', 'v', 'cognition'], ['admire', 'v', 'cognition'], ['dislike', 'v', 'cognition'],
    ['mourn', 'v', 'cognition'], ['grieve', 'v', 'cognition'], ['endure', 'v', 'cognition'], ['disobey', 'v', 'cognition'], ['rebel (v)', 'v', 'cognition'], ['invent', 'v', 'cognition'],
    ['reconcile', 'v', 'cognition'],
    // the body
    ['ache', 'v', 'body'], ['swell (body)', 'v', 'body'], ['recover', 'v', 'body'], ['nurse (v)', 'v', 'body'], ['conceive (child)', 'v', 'body'], ['inherit (v)', 'v', 'body'],
    // the weather and what things do
    ['rain (v)', 'v', 'nature'], ['snow (v)', 'v', 'nature'], ['thunder (v)', 'v', 'nature'], ['hail (v)', 'v', 'nature'], ['flood (v)', 'v', 'nature'], ['rust', 'v', 'nature'],
    ['leak', 'v', 'nature'], ['melt', 'v', 'nature'], ['simmer', 'v', 'nature'], ['glow', 'v', 'nature'], ['shine', 'v', 'nature'], ['flicker', 'v', 'nature'],
    ['overflow', 'v', 'nature'], ['dry (v)', 'v', 'nature'], ['soak', 'v', 'nature'], ['evaporate', 'v', 'nature'], ['bubble', 'v', 'nature'], ['smoke (v)', 'v', 'nature'],
    ['crackle', 'v', 'nature'],
    // the beasts' voices and ways
    ['bark (v)', 'v', 'animal'], ['howl', 'v', 'animal'], ['bleat', 'v', 'animal'], ['moo', 'v', 'animal'], ['neigh', 'v', 'animal'], ['crow (v)', 'v', 'animal'],
    ['chirp', 'v', 'animal'], ['buzz', 'v', 'animal'], ['hiss', 'v', 'animal'], ['roar', 'v', 'animal'], ['purr', 'v', 'animal'], ['peck', 'v', 'animal'],
    ['sting (v)', 'v', 'animal'], ['hatch', 'v', 'animal'], ['gallop', 'v', 'animal'], ['trot', 'v', 'animal'], ['tame (v)', 'v', 'animal'],
    // places
    ['puddle', 'n', 'nature'], ['creek', 'n', 'nature'], ['ledge', 'n', 'nature'],
    // a faith's words that most faiths have (a religion's own ideas are DJ's to name)
    ['hymn', 'n', 'religion'], ['incense', 'n', 'religion'], ['sermon', 'n', 'religion'], ['creed', 'n', 'religion'], ['relic', 'n', 'religion'], ['paradise', 'n', 'religion'],
    ['angel', 'n', 'religion'], ['forgiveness', 'n', 'religion'], ['vow', 'n', 'religion'], ['penance', 'n', 'religion'], ['holy day', 'n', 'religion'], ['miracle', 'n', 'religion'],
    ['vision', 'n', 'religion'], ['revelation', 'n', 'religion'], ['salvation', 'n', 'religion'], ['priestess', 'n', 'religion'], ['nun', 'n', 'religion'], ['abbot', 'n', 'religion'],
    ['novice', 'n', 'religion'], ['disciple', 'n', 'religion'], ['congregation', 'n', 'religion'], ['sect', 'n', 'religion'], ['heresy', 'n', 'religion'], ['blasphemy', 'n', 'religion'],
    ['taboo', 'n', 'religion'], ['purification', 'n', 'religion'], ['piety', 'n', 'religion'], ['meditation', 'n', 'religion'], ['chant', 'n', 'religion'], ['procession', 'n', 'religion'],
    ['martyr', 'n', 'religion'], ['sanctuary', 'n', 'religion'], ['sacredness', 'n', 'religion'],
    // and what is done with them
    ['sin (v)', 'v', 'religion'], ['preach', 'v', 'religion'], ['repent', 'v', 'religion'], ['anoint', 'v', 'religion'], ['consecrate', 'v', 'religion'], ['meditate', 'v', 'religion'],
    ['sacrifice (v)', 'v', 'religion'], ['atone', 'v', 'religion'], ['absolve', 'v', 'religion'], ['ordain', 'v', 'religion'], ['prophesy', 'v', 'religion'],
    // and said of them
    ['sacred', 'adj', 'religion'], ['divine', 'adj', 'religion'], ['pious', 'adj', 'religion'], ['profane', 'adj', 'religion'], ['sinful', 'adj', 'religion'], ['unclean', 'adj', 'religion'],
    ['eternal', 'adj', 'religion'], ['immortal', 'adj', 'religion'], ['blessed', 'adj', 'religion'], ['cursed', 'adj', 'religion'],
    // people
    ['bachelor', 'n', 'person'], ['midwife', 'n', 'person'], ['liar', 'n', 'person'], ['drunkard', 'n', 'person'], ['coward', 'n', 'person'], ['lover', 'n', 'person'],
    ['sweetheart', 'n', 'person'], ['acquaintance', 'n', 'person'],
    // meanings English has one word for and many languages two (WIDER_COLEX joins them where a language does not)
    ['older brother', 'n', 'kinship'], ['younger brother', 'n', 'kinship'], ['older sister', 'n', 'kinship'], ['younger sister', 'n', 'kinship'], ['mother\'s brother', 'n', 'kinship'], ['father\'s sister', 'n', 'kinship'],
    ['know (a person)', 'v', 'cognition'], ['wash (clothes)', 'v', 'action'], ['carry (on the back)', 'v', 'motion'], ['break (snap)', 'v', 'action'], ['put on (clothes)', 'v', 'action'], ['hot (to touch)', 'adj', 'quality'],
    ['cold (to touch)', 'adj', 'quality'], ['light blue', 'adj', 'colour'], ['wood', 'n', 'plant'], ['language (tongue)', 'n', 'speech'], ['bark (tree)', 'n', 'plant'], ['go (by vehicle)', 'v', 'motion'],
    ['cooked rice', 'n', 'food'],
];

/**
 * One word for two meanings, where one of them is a wider word (DJ, 30 Oct
 * 2026, the deeper dictionaries: "polysemy, CLICS-style"). The commonest
 * colexifications in the Database of Cross-Linguistic Colexifications
 * (CLICS) that the older list could not show: fire and flame, sky and
 * heaven, meat and flesh. Read as lexicon/colexify.js reads its pairs: `a`
 * the older meaning whose word spreads, `b` the wider meaning that takes it
 * or gets a word of its own (`partners` the compound's first part), `p`
 * roughly the share of the world's languages with one word for both. The
 * shares are rounded estimates from CLICS's spread of each pair, not counts.
 * Each pair draws from a stream of its own, so adding one moves no other.
 */
export const WIDER_COLEX = [
    // older pairs too (`older`: B need not be a wider word): cousins called brothers and sisters, the Hawaiian kin terms of about a
    // third of the world's societies (Murdock's Ethnographic Atlas), as in Hawaiian, Yoruba and much of Polynesia
    { key: 'brother-cousin', a: 'brother', b: 'cousin', p: 0.33, older: true, partners: ['other', 'far'], attested: 'Hawaiian, Yoruba and much of Polynesia call cousins brothers and sisters (the Hawaiian kin terms)' },
    { key: 'fire-flame', a: 'fire', b: 'flame', p: 0.45, partners: ['tongue', 'red'], attested: 'Japanese hi and many languages of Africa and the Americas name the fire and its flame with one word' },
    { key: 'sky-heaven', a: 'sky', b: 'heaven', p: 0.55, partners: ['god', 'high'], attested: 'German Himmel, French ciel and Russian nebo are the sky and heaven both; English split them' },
    { key: 'meat-flesh', a: 'meat', b: 'flesh', p: 0.55, partners: ['body', 'skin'], attested: 'German Fleisch and Spanish carne are meat and living flesh alike' },
    { key: 'earth-soil', a: 'earth', b: 'soil', p: 0.5, partners: ['black', 'field'], attested: 'Spanish tierra and German Erde are the earth and the soil in it' },
    { key: 'stone-rock', a: 'stone', b: 'rock', p: 0.5, partners: ['big', 'mountain'], attested: 'German Stein and Russian kamen’ serve for a pebble and a crag alike' },
    { key: 'see-look', a: 'see', b: 'look', p: 0.3, partners: [], attested: 'Japanese miru is to see and to look; English keeps them apart' },
    { key: 'look-watch', a: 'look', b: 'watch', p: 0.4, partners: [], attested: 'Spanish mirar is to look and to watch' },
    { key: 'hear-listen', a: 'hear', b: 'listen', p: 0.35, partners: [], attested: 'Japanese kiku is to hear and to listen (and to ask)' },
    { key: 'borrow-lend', a: 'borrow', b: 'lend', p: 0.4, partners: [], attested: 'German leihen and Russian odolzhit’ serve for borrowing and lending' },
    { key: 'fog-mist', a: 'fog', b: 'mist', p: 0.55, partners: ['thin', 'morning'], attested: 'German Nebel is fog and mist alike' },
    { key: 'word-speech', a: 'word', b: 'speech', p: 0.3, partners: ['many', 'long'], attested: 'Greek logos is the word and the speech made of words' },
    { key: 'spirit-ghost', a: 'spirit', b: 'ghost', p: 0.35, partners: ['dead', 'night'], attested: 'German Geist is the spirit and the ghost' },
    { key: 'shadow-ghost', a: 'shadow', b: 'ghost', p: 0.12, partners: ['dead', 'night'], attested: 'Homer’s dead are skiai, "shadows"; many languages call a ghost the shadow of the dead' },
    { key: 'old-ancient', a: 'old', b: 'ancient', p: 0.45, partners: [], attested: 'Japanese furui and Russian staryi serve for old and ancient' },
    { key: 'know-recognise', a: 'know', b: 'recognise', p: 0.3, partners: [], attested: 'Old English cnāwan was to know and to recognise' },
    { key: 'belly-stomach', a: 'belly', b: 'stomach', p: 0.45, partners: ['food', 'inside'], attested: 'Russian zhivot and Japanese onaka are the belly and the stomach in everyday speech' },
    { key: 'sea-ocean', a: 'sea', b: 'ocean', p: 0.5, partners: ['big', 'great'], attested: 'Japanese umi is the sea and the ocean' },
    { key: 'war-battle', a: 'war', b: 'battle', p: 0.25, partners: ['one', 'day'], attested: 'Mandarin zhàn is war and battle; Old English hild was both' },
    { key: 'door-gate', a: 'door', b: 'gate', p: 0.4, partners: ['big', 'town'], attested: 'Spanish puerta is a door and a gate' },
    { key: 'needle-pin', a: 'needle', b: 'pin', p: 0.35, partners: ['small', 'head'], attested: 'Japanese hari is a needle and a pin' },
    { key: 'money-coin', a: 'money', b: 'coin', p: 0.35, partners: ['round', 'metal'], attested: 'Spanish moneda is a coin and money; many words for money were the coin’s name' },
    { key: 'time-weather', a: 'time', b: 'weather', p: 0.15, partners: ['sky', 'day'], attested: 'Spanish tiempo and French temps are time and the weather' },
    { key: 'taste-flavour', a: 'taste', b: 'flavour', p: 0.55, partners: [], attested: 'Spanish sabor and German Geschmack are taste and flavour' },
    { key: 'sound-noise', a: 'sound', b: 'noise', p: 0.4, partners: ['bad', 'loud'], attested: 'Japanese oto is a sound and a noise' },
    { key: 'ask-pray', a: 'ask', b: 'pray', p: 0.3, partners: [], attested: 'Italian pregare is to pray and to beg; Old English biddan to ask and to pray' },
    { key: 'chicken-hen', a: 'chicken', b: 'hen', p: 0.5, partners: ['female', 'mother'], attested: 'Spanish gallina is the hen and the chicken as a kind' },
    { key: 'pig-boar', a: 'pig', b: 'boar', p: 0.3, partners: ['wild', 'forest'], attested: 'many languages call the boar the "wild pig" or simply the pig: Mandarin y\u011bzh\u016b, French sanglier from "solitary pig"' },
    { key: 'flower-blossom', a: 'flower', b: 'blossom', p: 0.6, partners: ['tree', 'spring'], attested: 'Spanish flor and Japanese hana are the flower and the blossom' },
    { key: 'tree-timber', a: 'tree', b: 'timber', p: 0.45, partners: ['dry', 'cut'], attested: 'Japanese ki and Russian drevo name the tree and its wood; tree and wood is among the commonest colexifications in CLICS' },
    /**
     * Meanings cut less like English (DJ, 22 Dec 2026, yes). The dozen commonest colexifications of CLICS3 (Rzymski et al. 2020,
     * 3,156 languages) first. CLICS counts the languages that join a pair, not those asked, so the shares are read off the one
     * pair both it and WALS have: hand and arm, 294 languages in CLICS and 37% of WALS 129A's. The rest are attested in the
     * languages named, their shares estimates, and so marked.
     */
    { key: 'tree-wood', a: 'tree', b: 'wood', p: 0.44, partners: ['dry', 'cut'], attested: 'CLICS3’s commonest: one word for the tree and its wood in 348 languages of 59 families (Russian derevo, Danish trae)' },
    { key: 'moon-month', a: 'moon', b: 'month', p: 0.41, older: true, partners: ['one', 'whole'], attested: 'CLICS3: moon and month one word in 324 languages of 57 families (Turkish ay, Hawaiian mahina)' },
    { key: 'claw-fingernail', a: 'claw', b: 'fingernail', p: 0.3, older: true, partners: ['finger', 'hand'], attested: 'CLICS3: fingernail and claw one word in 236 languages of 55 families (Spanish uña, Russian nogot’ apart)' },
    { key: 'foot-leg', a: 'foot', b: 'leg', p: 0.44, older: true, partners: ['long', 'big'], attested: 'CLICS3: leg and foot one word in 349 languages of 52 families (Russian noga, Japanese ashi)' },
    { key: 'skin-bark-tree', a: 'skin', b: 'bark (tree)', p: 0.26, partners: ['tree', 'wood'], attested: 'CLICS3: skin and bark one word in 209 languages of 49 families (Mandarin pí)' },
    { key: 'skin-leather', a: 'skin', b: 'leather', p: 0.3, older: true, partners: ['dry', 'cow'], attested: 'CLICS3: skin and leather one word in 236 languages of 46 families (Spanish piel, German Haut and Leder apart)' },
    { key: 'word-language', a: 'word', b: 'language', p: 0.19, older: true, partners: ['many', 'people'], attested: 'CLICS3: word and language one word in 148 languages of 49 families (Korean mal)' },
    { key: 'woman-wife', a: 'woman', b: 'wife', p: 0.36, older: true, partners: ['house', 'own'], attested: 'CLICS3: woman and wife one word in 289 languages of 44 families (German Frau, French femme)' },
    { key: 'man-male-husband', a: 'man (male)', b: 'husband', p: 0.3, older: true, partners: ['house', 'own'], attested: 'man and husband one word, the pair of woman and wife (German Mann, French homme apart; Russian muzh from the old word for man)' },
    { key: 'earth-land', a: 'earth', b: 'land', p: 0.2, older: true, partners: ['wide', 'field'], attested: 'CLICS3: earth and land one word in 159 languages of 43 families (Russian zemlya)' },
    { key: 'path-road', a: 'path', b: 'road', p: 0.17, older: true, partners: ['big', 'king'], attested: 'CLICS3: path and road one word in 133 languages of 43 families' },
    { key: 'dish-food-plate', a: 'dish (food)', b: 'plate', p: 0.2, partners: ['food', 'flat'], attested: 'CLICS3: dish and plate one word in 155 languages of 44 families' },
    { key: 'sun-day', a: 'sun', b: 'day', p: 0.25, older: true, partners: ['one', 'light'], attested: 'Hungarian nap, Japanese hi and Mandarin rì are the sun and the day (CLICS; the share is estimated)' },
    { key: 'house-home', a: 'house', b: 'home', p: 0.45, older: true, partners: ['own', 'mother'], attested: 'Russian dom, Spanish casa and Japanese uchi are house and home (share estimated)' },
    { key: 'hear-understand', a: 'hear', b: 'understand', p: 0.15, older: true, partners: [], attested: 'French entendre was to understand and is now to hear; many Australian and Bantu languages hear and understand with one verb (share estimated)' },
    { key: 'say-speak', a: 'say', b: 'speak', p: 0.25, older: true, partners: [], attested: 'Japanese iu and many languages say and speak with one verb (CLICS; share estimated)' },
    { key: 'bird-chicken', a: 'bird', b: 'chicken', p: 0.15, older: true, partners: ['house', 'tame'], attested: 'English fowl was any bird; across New Guinea the hen is simply the bird (share estimated)' },
    { key: 'fire-firewood', a: 'fire', b: 'firewood', p: 0.3, partners: ['dry', 'wood'], attested: 'fire and firewood one word across Australia and New Guinea (Schapper et al. 2016; share estimated)' },
    { key: 'money-silver', a: 'money', b: 'silver', p: 0.2, older: true, partners: ['white', 'metal'], attested: 'French argent, Hebrew kesef and Quechua qullqi are silver and money (share estimated)' },
    { key: 'child-son', a: 'child', b: 'son', p: 0.2, older: true, partners: ['man (male)', 'young'], attested: 'child and son one word (Greek pais, Latin puer was a boy; share estimated)' },
    { key: 'breast-milk', a: 'breast', b: 'milk', p: 0.2, older: true, partners: ['white', 'sweet'], attested: 'breast and milk one word across Australia and in Austronesian susu (share estimated)' },
    { key: 'messenger-angel', a: 'messenger', b: 'angel', p: 0.3, partners: ['sky', 'god'], attested: 'Greek angelos and Hebrew mal’akh are the messenger and the angel (share estimated)' },
    { key: 'song-hymn', a: 'song', b: 'hymn', p: 0.35, partners: ['god', 'holy'], attested: 'German Kirchenlied, a church song, and the plain word for song elsewhere (share estimated)' },
    { key: 'garden-paradise', a: 'garden', b: 'paradise', p: 0.2, partners: ['god', 'sky'], attested: 'Old Persian pairidaeza, a walled garden, gave paradise; Arabic janna is garden and paradise (share estimated)' },
    { key: 'student-disciple', a: 'student', b: 'disciple', p: 0.45, partners: ['holy', 'young'], attested: 'Greek mathētēs, Arabic tilmīdh and Sanskrit śiṣya are pupil and disciple (share estimated)' },
    { key: 'speech-sermon', a: 'speech', b: 'sermon', p: 0.35, partners: ['god', 'holy'], attested: 'Greek homilia was talk before it was a sermon; Arabic khuṭba is a speech and the sermon (share estimated)' },
    { key: 'smoke-incense', a: 'smoke', b: 'incense', p: 0.2, partners: ['sweet', 'god'], attested: 'Sanskrit dhūpa, incense, belongs with dhūma, smoke (share estimated)' },
    { key: 'mercy-forgiveness', a: 'mercy', b: 'forgiveness', p: 0.35, partners: [], attested: 'Latin venia is favour, mercy and pardon (share estimated)' },
    { key: 'regret-repent', a: 'regret', b: 'repent', p: 0.45, partners: [], attested: 'Greek metamelomai and Mandarin huǐ are to regret and to repent (share estimated)' },
    { key: 'teach-preach', a: 'teach', b: 'preach', p: 0.25, partners: [], attested: 'Hebrew limmed and Old English lǣran were to teach and to preach (share estimated)' },
    { key: 'holy-sacred', a: 'holy', b: 'sacred', p: 0.8, partners: [], attested: 'few languages keep English’s two words, holy and sacred (share estimated)' },
    { key: 'thaw-melt', a: 'thaw', b: 'melt', p: 0.7, partners: [], attested: 'Russian tayat’ and Spanish derretir serve for snow and butter alike (share estimated)' },
    { key: 'drip-leak', a: 'drip', b: 'leak', p: 0.45, partners: [], attested: 'Spanish gotear is to drip and to leak (share estimated)' },
    { key: 'shout-bark-v', a: 'shout', b: 'bark (v)', p: 0.15, partners: [], attested: 'one verb for a man’s shout and a dog’s bark in several languages (share estimated)' },
    { key: 'roar-howl', a: 'roar', b: 'howl', p: 0.4, partners: [], attested: 'German heulen and Russian revet’ cover howling, wailing and roaring (share estimated)' },
    { key: 'cry-sob', a: 'cry', b: 'sob', p: 0.5, partners: [], attested: 'crying and sobbing one verb (share estimated)' },
    { key: 'jump-leap', a: 'jump', b: 'leap', p: 0.8, partners: [], attested: 'few languages keep English’s two words, jump and leap (share estimated)' },
    { key: 'jump-hop', a: 'jump', b: 'hop', p: 0.55, partners: [], attested: 'Spanish saltar is to jump and to hop (share estimated)' },
    { key: 'burn-shine', a: 'burn', b: 'shine', p: 0.1, partners: [], attested: 'Sanskrit śuc- is to burn and to shine (share estimated)' },
    { key: 'shine-glow', a: 'shine', b: 'glow', p: 0.55, partners: [], attested: 'shining and glowing one verb (share estimated)' },
    { key: 'brother-older-brother', a: 'brother', b: 'older brother', p: 0.45, partners: ['old', 'big'], attested: 'English brother does not tell older from younger; Japanese ani and otōto, Hungarian bátya and öcs, Mandarin gē and dì do (about half of the world’s languages by estimate; Murdock 1968)' },
    { key: 'brother-younger-brother', a: 'brother', b: 'younger brother', p: 0.45, partners: ['young', 'small'], attested: 'Japanese otōto, Hungarian öcs, Mandarin dì, Turkish kardeş beside ağabey (share estimated)' },
    { key: 'sister-older-sister', a: 'sister', b: 'older sister', p: 0.45, partners: ['old', 'big'], attested: 'Japanese ane, Hungarian nővér, Turkish abla, Mandarin jiě (share estimated)' },
    { key: 'sister-younger-sister', a: 'sister', b: 'younger sister', p: 0.45, partners: ['young', 'small'], attested: 'Japanese imōto, Hungarian húg, Mandarin mèi (share estimated)' },
    { key: 'uncle-mother-s-brother', a: 'uncle', b: 'mother\'s brother', p: 0.35, older: true, partners: ['mother'], attested: 'Latin avunculus beside patruus, Turkish dayı beside amca, Hindi māmā beside cācā (share estimated)' },
    { key: 'aunt-father-s-sister', a: 'aunt', b: 'father\'s sister', p: 0.35, older: true, partners: ['father'], attested: 'Latin amita beside matertera, Turkish hala beside teyze, Hindi būā beside mausī (share estimated)' },
    { key: 'know-know-a-person', a: 'know', b: 'know (a person)', p: 0.55, partners: [], attested: 'French savoir and connaître, German wissen and kennen, Mandarin zhīdào and rènshi; English and Russian have one (share estimated)' },
    { key: 'wash-wash-clothes', a: 'wash', b: 'wash (clothes)', p: 0.55, partners: [], attested: 'Russian myt’ and stirat’, Latin lavāre and Greek plynō beside louō (share estimated)' },
    { key: 'carry-carry-on-the-back', a: 'carry', b: 'carry (on the back)', p: 0.45, partners: [], attested: 'Japanese ou, Korean jida, Mandarin bēi; Tzeltal has a verb for each way of carrying (share estimated)' },
    { key: 'break-break-snap', a: 'break', b: 'break (snap)', p: 0.5, partners: [], attested: 'Mandarin duàn beside pò, Japanese oru beside kowasu: a stick snaps, a pot smashes (Majid et al. 2008; share estimated)' },
    { key: 'wear-put-on-clothes', a: 'wear', b: 'put on (clothes)', p: 0.45, partners: [], attested: 'Japanese kiru is to put on and to wear; English keeps them apart (share estimated)' },
    { key: 'hot-hot-to-touch', a: 'hot', b: 'hot (to touch)', p: 0.7, partners: [], attested: 'English and French have one hot; Korean tteugeopda is hot to the touch, deopda hot weather (Koptjevskaja-Tamm 2015; share estimated)' },
    { key: 'cold-cold-to-touch', a: 'cold', b: 'cold (to touch)', p: 0.7, partners: [], attested: 'Japanese tsumetai is cold to the touch, samui cold weather; Korean likewise (Koptjevskaja-Tamm 2015; share estimated)' },
    { key: 'blue-light-blue', a: 'blue', b: 'light blue', p: 0.9, partners: ['sky', 'pale'], attested: 'Russian goluboy and Greek galázio are the light blue, siniy and ble the dark (few languages; share estimated)' },
    { key: 'go-go-by-vehicle', a: 'go', b: 'go (by vehicle)', p: 0.8, partners: [], attested: 'German gehen and fahren, Russian idti and yekhat’ (share estimated)' },
    { key: 'rice-cooked-rice', a: 'rice', b: 'cooked rice', p: 0.6, partners: ['hot', 'white'], attested: 'Japanese kome and gohan, Malay beras and nasi (share estimated)' },
];

/**
 * Meaning shifts into the wider vocabulary (lexicon/semantics.js planWiderShifts): an older
 * word takes on a new meaning as on Earth, the feather becoming the pen,
 * the camp the castle, a noise a rumour. The older word keeps its first
 * sense where nothing else carries it (a second sense of the same word);
 * the wider word it lands on gives way. Each [from, to, type, the Earth
 * precedent].
 */
export const WIDER_SHIFTS = [
    ["feather", "pen", "metonymy", "Latin penna \"feather\" became the pen, cut from a quill; English pen from it"],
    ["salt", "wages", "metonymy", "Latin salarium, the soldier's salt money, gave English salary"],
    ["livestock", "wealth", "metonymy", "Latin pecunia \"money\" from pecus \"cattle\"; Old English feoh \"cattle\" gave English fee"],
    ["camp", "castle", "narrowing", "Latin castra \"camp\" gave castellum and English castle"],
    ["stranger", "pilgrim", "narrowing", "Latin peregrinus \"foreigner\" became the pilgrim"],
    ["spirit", "demon", "pejoration", "Greek daimon, a spirit or godling, became the demon"],
    ["spirit", "ghost", "narrowing", "Old English gast was any spirit before it was the dead's"],
    ["picture", "idol", "narrowing", "Greek eidolon \"image\" became the idol"],
    ["general (n)", "emperor", "amelioration", "Latin imperator, a victorious general, became the emperor"],
    ["assembly", "council", "narrowing", "Latin concilium \"a calling together\" became the council"],
    ["courtyard", "court (law)", "metonymy", "Latin cohors \"yard\" gave the court, the king's and then the judge's"],
    ["storehouse", "shop", "narrowing", "Old English sceoppa \"shed, booth\" gave English shop"],
    ["storehouse", "cellar", "narrowing", "Latin cellarium \"storeroom\" became the cellar"],
    ["flock", "troop", "metaphor", "French troupe from troupeau \"flock\""],
    ["flag", "banner", "narrowing", "Old French baniere, a flag that marked a lord's men"],
    ["reed", "cannon", "metaphor", "Latin canna \"reed, tube\" gave Italian cannone and English cannon"],
    ["tooth", "comb", "metaphor", "Sanskrit jambha \"tooth\" is cognate with Greek gomphos and Old English camb \"comb\""],
    ["clay", "brick", "metonymy", "the word for clay names the brick across the Near East (Akkadian libittu, Arabic tub)"],
    ["clay", "pottery", "metonymy", "Greek keramos \"potter's clay\" became ceramics"],
    ["seal (stamp)", "coin", "metonymy", "a coin is a stamped piece; Latin moneta, the mint, from the temple of Juno Moneta"],
    ["feast", "festival", "narrowing", "Latin festum \"feast\" gave festival and English feast both"],
    ["knowledge", "wisdom", "amelioration", "Greek sophia, skill in a craft, became wisdom"],
    ["heart", "courage", "metaphor", "Latin cor \"heart\" gave French courage and English courage"],
    ["pity", "mercy", "narrowing", "Latin pietas \"duty, devotion\" became pity, and misericordia mercy"],
    ["noise", "rumour", "metonymy", "Latin rumor \"a noise, a murmur\" became the rumour"],
    ["word", "proverb", "narrowing", "Latin proverbium from verbum \"word\"; Greek logos for a saying"],
    ["song", "poem", "narrowing", "Greek ode \"song\" became the ode; a poem was sung before it was written"],
    ["leaf", "page", "metaphor", "English leaf of a book; Latin folium \"leaf\" gave folio"],
    ["sign (symbol)", "letter (of alphabet)", "narrowing", "Greek gramma \"a mark\" became the letter"],
    ["cloth", "map", "metonymy", "Latin mappa \"napkin, cloth\" gave the map, drawn on cloth"],
    ["shelter", "harbour", "narrowing", "Old English herebeorg \"army shelter\" gave English harbour"],
    ["fire", "flame", "narrowing", "the word for fire names the flame in many languages (CLICS)"],
    ["hearth", "kitchen", "metonymy", "Latin focus \"hearth\" gave the place the food is cooked, and French feu \"fire\""],
    ["guard (n)", "prison", "metonymy", "the guard names the guardhouse and the gaol (Old French gaole, a cage)"],
    ["chief", "prince", "narrowing", "Latin princeps \"the first, the chief\" became the prince"],
    ["kingdom", "empire", "broadening", "Latin imperium \"command\" became the realm of an emperor"],
    ["gift", "tribute", "narrowing", "a gift to a lord becomes the tribute owed him (Latin tributum)"],
    ["price", "tax", "narrowing", "Latin taxare \"to assess, set the price\" gave English tax"],
    ["debt", "loan", "metonymy", "Old Norse lan, a lending, and the debt it makes"],
    ["dust", "gunpowder", "narrowing", "English powder, French poudre \"dust\", Latin pulvis"],
    ["roof", "tile", "metonymy", "Latin tegula \"tile\" from tegere \"to cover\", as the roof covers"],
    ["sky", "heaven", "metaphor", "the sky names heaven in most of the world's languages"],
];
