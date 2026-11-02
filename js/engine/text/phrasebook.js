/**
 * A phrasebook (31 Oct 2026): what a traveller needs in a language, by
 * section, in plain English the translator reads, as Lonely Planet and the
 * old Baedekers set theirs out. The only names are canon ones filled in when
 * the book is set: the country that speaks the language and its largest city
 * (as texts.js fills them), and Lastnu, the language everyone uses.
 */

export const PHRASEBOOK = [
    {
        id: 'meeting', title: 'Meeting people',
        phrases: ['Hello.', 'Good morning.', 'Good evening.', 'Good night.', 'Goodbye.', 'How are you?', 'I am well, thank you.', 'What is your name?',
            'Where do you come from?', 'I come from {country}.', 'Thank you.', 'Please.', 'Yes.', 'No.', 'Excuse me.'],
    },
    {
        id: 'talking', title: 'Understanding',
        phrases: ['I do not understand.', 'Do you speak Lastnu?', 'Please speak slowly.', 'What does this mean?', 'Say it again, please.'],
    },
    {
        id: 'around', title: 'Getting around',
        phrases: ['Where is the market?', 'Where is the road to {city}?', 'Is it far?', 'It is near.', 'Go left.', 'Go right.', 'Go straight on.',
            'Where can I sleep?', 'When does the ship leave?'],
    },
    {
        id: 'food', title: 'Food and drink',
        phrases: ['I am hungry.', 'I am thirsty.', 'Water, please.', 'Bread and salt, please.', 'How much is this?', 'This is too expensive.', 'The food is good.', 'I do not eat meat.'],
    },
    {
        id: 'town', title: 'In the town',
        phrases: ['Where is the temple?', 'Where is the inn?', 'I want to buy fish.', 'Open the door.'],
    },
    {
        id: 'help', title: 'Help',
        phrases: ['Help!', 'Call a doctor!', 'I am sick.', 'I am lost.', 'Thief!', 'Fire!', 'Leave me alone.'],
    },
];

/**
 * Conversations (2 Nov 2026, for hearing the languages spoken between two
 * people): short scenes a traveller meets, as a course book's dialogues go,
 * the two speakers said in two voices. The speakers are roles, not people
 * with names, and the only names are the canon ones the book is set with.
 */
export const CONVERSATIONS = [
    {
        id: 'meeting', title: 'Meeting someone', who: ['A traveller', 'Someone of the town'],
        lines: [[0, 'Good morning.'], [1, 'Good morning. How are you?'], [0, 'I am well, thank you. And you?'], [1, 'I am well too. Where do you come from?'],
            [0, 'I come from far away.'], [1, 'Welcome to {city}!'], [0, 'Thank you.']],
    },
    {
        id: 'way', title: 'Asking the way', who: ['A traveller', 'Someone in the street'],
        lines: [[0, 'Excuse me.'], [1, 'Yes?'], [0, 'Where is the market?'], [1, 'Go straight on, then go left.'], [0, 'Is it far?'],
            [1, 'No, it is near.'], [0, 'Thank you.'], [1, 'Goodbye.']],
    },
    {
        id: 'market', title: 'At the market', who: ['A traveller', 'A trader'],
        lines: [[1, 'Good morning! Good fish and good bread!'], [0, 'How much is this fish?'], [1, 'Three coins.'], [0, 'This is too expensive.'],
            [1, 'Two coins, then.'], [0, 'Good. Bread and salt, please.'], [1, 'Thank you. Come again!']],
    },
    {
        id: 'inn', title: 'At the inn', who: ['A traveller', 'The innkeeper'],
        lines: [[0, 'Good evening. Where can I sleep?'], [1, 'Here. Are you hungry?'], [0, 'I am hungry and thirsty.'], [1, 'The food is good. Do you eat meat?'],
            [0, 'No. I do not eat meat.'], [1, 'Then fish and bread, and water.'], [0, 'Thank you. Good night.'], [1, 'Good night.']],
    },
];

/** The numbers a phrasebook lists. */
export const PHRASEBOOK_NUMBERS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 50, 100, 1000];
