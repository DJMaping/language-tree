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

/** The numbers a phrasebook lists. */
export const PHRASEBOOK_NUMBERS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 50, 100, 1000];
