/**
 * An evening on the radio in Lastnu, the world's language (2 Nov 2026, DJ:
 * "expand the radio for the big language"): the 1764 FLLA World Cup's last
 * week as a world service would have put it out. The time signal and the news,
 * the quarter-finals' results read from the studio, the two semi-finals and
 * the match for third place called from the grounds, a song for the break if one is given
 * (tools/voice/sing.py), then the final, and good night.
 *
 * Every team, ground, crowd, scorer and minute is the wiki's (1764 FLLA World
 * Cup); the play between the goals is colour, with only each match's scorers.
 *
 *   node scripts/radio-show.js [out.wav] [--song=path.wav]
 */

import { studio, callMatch } from './radio-kit.js';

const args = process.argv.slice(2);
const out = args.find((a) => !a.startsWith('--')) || 'lastnu-world-service-1764.wav';
const song = (args.find((a) => a.startsWith('--song=')) || '').slice(7);

// the knockout matches of 1764, as the wiki has them
const SEMI_1 = { home: 'Verusa', away: 'Emara', ground: 'Estadio Rovik', city: 'Rovik', crowd: '72,600', round: 'first semi-final',
    goals: [{ minute: 41, team: 'Emara', scorer: 'Ravar' }, { minute: 79, team: 'Emara', scorer: 'Brunsbeck' }] };
const SEMI_2 = { home: 'Easuhura', away: 'Seytinemas', ground: 'Zunle Olympic Arena', city: 'Zunle', crowd: '63,800', round: 'second semi-final',
    goals: [{ minute: 27, team: 'Easuhura', scorer: 'Mavari' }, { minute: 56, team: 'Seytinemas', scorer: 'Lemniska' }, { minute: 76, team: 'Easuhura', scorer: 'Karelis' }] };
const THIRD = { home: 'Verusa', away: 'Seytinemas', ground: 'Tavik Park', city: 'Tavik', crowd: '56,800', round: 'match for third place',
    goals: [{ minute: 24, team: 'Verusa', scorer: 'Vellholm' }, { minute: 33, team: 'Seytinemas', scorer: 'Lemniska' }, { minute: 51, team: 'Verusa', scorer: 'Ostroski' },
        { minute: 69, team: 'Seytinemas', scorer: 'Borek' }, { minute: 88, team: 'Verusa', scorer: 'Lehrek' }] };
const FINAL = { home: 'Emara', away: 'Easuhura', ground: 'Tirna National Stadium', city: 'Tirna', crowd: '85,720', round: 'final of the World Cup',
    goals: [{ minute: 33, team: 'Easuhura', scorer: 'Mavari', how: 'free kick' }, { minute: 49, team: 'Emara', scorer: 'Ravar', how: 'penalty' }, { minute: 79, team: 'Easuhura', scorer: 'Karelis' }] };

const s = studio({ lang: 'lastnu', voice: 'hf_alpha', seconds: 1500, year: 1765 });
const desk = { v: 'hf_alpha' }, ground = { v: 'im_nicola' };

// the time signal, the chime, the news
s.pause(0.5);
s.pips();
s.chime();
s.say('Good evening.', desk);
s.say('This is the news in Lastnu.', { ...desk, gap: 0.9 });
s.say('Easuhura are the champions of the world for the first time.', desk);
s.say('In the final in Tirna, Easuhura beat Emara.', desk);
s.say('Easuhura scored two goals, and Emara scored one.', desk);
s.say('Verusa won the match for third place.', { ...desk, gap: 1.2 });
s.chime();

// the quarter-finals, from the studio
s.say('First, the quarter-finals.', { ...desk, gap: 0.8 });
s.say('In Tirna, Verusa and Finae each scored one goal.', desk);
s.say('Vellholm scored for Verusa, and Bhadra scored for Finae.', desk);
s.say('Verusa won on penalties, six to five.', { ...desk, gap: 0.9 });
s.say('In Rovik, Easuhura beat the hosts Raledria.', desk);
s.say('Karelis scored after 67 minutes.', { ...desk, gap: 0.9 });
s.say('In Tavik, Seytinemas beat Siana.', desk);
s.say('Lemniska and Borek scored.', { ...desk, gap: 0.9 });
s.say('In Zunle, Emara beat Sanagara.', desk);
s.say('Emara scored two goals, and Sanagara scored one.', desk);
s.say('Ravar scored two goals.', { ...desk, gap: 1.2 });

// the semi-finals and the third place, from the grounds
s.say('Now we go to Rovik for the first semi-final.', { ...desk, gap: 1 });
callMatch(s, SEMI_1, ground);
s.say('Now we go to Zunle for the second semi-final.', { ...desk, gap: 1 });
callMatch(s, SEMI_2, ground);
s.chime();
// (a song for the break only if one is given: DJ dropped the songs, 4 Nov 2026)
if (song) {
    s.say('Now some music.', { ...desk, gap: 0.8 });
    s.music(song, { upTo: 75 });
}
s.say('Now we go to Tavik for the match for third place.', { ...desk, gap: 1 });
callMatch(s, THIRD, ground);

// the final, and good night
s.chime();
s.say('And now, the final of the World Cup.', { ...desk, gap: 1 });
callMatch(s, FINAL, ground);
s.say('Easuhura are the champions of the world.', { ...desk, gap: 0.6 });
s.say('That was the news in Lastnu.', desk);
s.say('Good night.', { ...desk, gap: 1 });
s.chime();
s.finish(out);
