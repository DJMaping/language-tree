/**
 * What a sign can be made from: forty meanings, each with several images a
 * signing community might have seized on (DJ, 19 Dec 2026).
 *
 * Unrelated sign languages choose different images for the same thing: ASL
 * has TREE as a forearm trunk with a shaking hand for the crown; Danish Sign
 * Language draws the trunk and crown with both hands; Chinese Sign Language
 * traces a trunk upward. All of them are iconic, none is shared. Which image a
 * language picks is one draw from its own stream, so two languages coin the
 * same sign only by the descent the lineage records, or by chance where an
 * image is nearly forced (pointing to the eye for EYE). That is why BSL and
 * ASL, spoken around by the same English, share few signs (Woodward's 1978
 * counts put ASL and French Sign Language at about three signs in five).
 *
 * Each image is [motivation, what the hands depict, form spec]. The spec is
 * read by params.parseSpec; `a|b` offers alternatives the founders draw from.
 * Motivations (after Taub 2001; Klima and Bellugi 1979; Pizzuto and Volterra
 * 2000): `pointing` (indexical, touching or pointing at the thing),
 * `handling` (the hand shows how the object is held or handled), `depicting`
 * (the hand stands for the thing or traces its shape), `action` (the hands
 * mime what is done), `metaphor` (a body-based extension: the forehead for the
 * mind), `gesture` (a hearing gesture the community already used).
 */

/** How motivated each kind of image is when first coined (0 is arbitrary, 1 transparent). */
export const MOTIVATION = { pointing: 0.97, handling: 0.88, action: 0.86, depicting: 0.82, gesture: 0.7, metaphor: 0.55 };

export const CONCEPTS = [
    { key: 'I', gloss: 'I', freq: 1, images: [
        ['pointing', 'point at your own chest', 'hs=1 pr=b fg=b loc=Cs con=touch'],
        ['pointing', 'point at your own nose', 'hs=1 pr=b fg=b loc=Ns con=touch'],
        ['pointing', 'thumb pressed to the chest', 'hs=Ag pr=b fg=u loc=Cs con=touch'],
    ] },
    { key: 'you', gloss: 'you (sg)', freq: 1, images: [
        ['pointing', 'point at the person addressed', 'hs=1 pr=b fg=f loc=N'],
        ['pointing', 'an open hand held out toward them', 'hs=B pr=u fg=f loc=N'],
        ['pointing', 'a nod of the finger toward them', 'hs=1 pr=b fg=f loc=N mov=out size=s'],
    ] },
    { key: 'woman', gloss: 'woman', freq: 0.8, images: [
        ['metaphor', 'the line of the jaw under a bonnet', 'hs=Ag pr=i fg=u loc=Ck mov=down|across'],
        ['depicting', 'a braid hanging by the ear', 'hs=1|X pr=i fg=d loc=Ea mov=down'],
        ['depicting', 'the curve of the breast', 'hs=C pr=b fg=i loc=Cs two=sym size=s'],
    ] },
    { key: 'man', gloss: 'man (male)', freq: 0.8, images: [
        ['depicting', 'the brim of a cap at the brow', 'hs=Bb|B pr=d fg=f loc=Fh mov=out size=s'],
        ['depicting', 'a beard stroked down', 'hs=C pr=i fg=d loc=Ch mov=down'],
        ['depicting', 'the breadth of the shoulders', 'hs=B pr=d fg=i loc=Sh two=sym mov=apart'],
    ] },
    { key: 'child', gloss: 'child', freq: 0.8, images: [
        ['depicting', 'the height of a small child', 'hs=B pr=d fg=f loc=N mov=down size=s'],
        ['action', 'rocking a baby in the arms', 'hs=B pr=u fg=i loc=Ab two=sym mov=across rep=2'],
        ['depicting', 'a small person, one finger standing low', 'hs=1 pr=b fg=u loc=N size=s mov=down'],
    ] },
    { key: 'mother', gloss: 'mother', freq: 0.9, images: [
        ['metaphor', 'the breast that feeds the child', 'hs=C pr=b fg=i loc=Cs con=tap rep=2'],
        ['metaphor', 'the chin, the lower face of the woman', 'hs=5 pr=i fg=u loc=Ch con=tap'],
        ['action', 'woman, then cradling the infant', 'hs=Ag pr=i fg=u loc=Ck con=touch then hs=B pr=u fg=i loc=Ab mov=across two=sym'],
    ] },
    { key: 'father', gloss: 'father', freq: 0.9, images: [
        ['metaphor', 'the brow, the head of the house', 'hs=5 pr=i fg=u loc=Fh con=tap'],
        ['depicting', 'a moustache stroked outward', 'hs=1 pr=b fg=i loc=Mo mov=across'],
        ['depicting', 'man, then the large shoulders', 'hs=Bb pr=d fg=f loc=Fh con=touch then hs=A pr=d fg=f loc=Sh two=sym mov=apart'],
    ] },
    { key: 'name', gloss: 'name', freq: 0.8, images: [
        ['depicting', 'a name written on the other hand', 'hs=U pr=d fg=f loc=Hb con=tap two=base ndhs=B'],
        ['action', 'the mouth calls, the voice goes out', 'hs=1 pr=b fg=f loc=Mo mov=out'],
        ['depicting', 'a label pinned to the chest', 'hs=Pn pr=b fg=i loc=Cs con=touch'],
        ['depicting', 'what is said, then a label on the chest', 'hs=1 pr=b fg=u loc=Mo con=touch then hs=Pn pr=b fg=i loc=Cs con=touch'],
    ] },
    { key: 'water', gloss: 'water', freq: 0.9, images: [
        ['action', 'a cup tipped to the mouth', 'hs=C pr=i fg=u loc=Mo mov=bend'],
        ['depicting', 'running water, fingers rippling', 'hs=4 pr=d fg=f loc=N mov=wiggle'],
        ['depicting', 'drops at the lips', 'hs=W pr=b fg=u loc=Ch con=tap rep=2'],
    ] },
    { key: 'fire', gloss: 'fire', freq: 0.7, images: [
        ['depicting', 'flames flickering upward', 'hs=5 pr=b fg=u loc=N mov=wiggle'],
        ['action', 'sparks struck from a flint', 'hs=Pn pr=d fg=f loc=N mov=flick two=base ndhs=S'],
        ['depicting', 'heat rising in claws', 'hs=Cl pr=b fg=u loc=N mov=up two=sym'],
    ] },
    { key: 'sun', gloss: 'sun', freq: 0.8, images: [
        ['depicting', 'the circle of the sun overhead', 'hs=1 pr=d fg=u loc=Hd mov=circle'],
        ['depicting', 'rays opening from a point', 'hs=O pr=d fg=u loc=Hd mov=open'],
        ['depicting', 'bright light at the eyes', 'hs=C pr=b fg=u loc=Ey mov=close'],
    ] },
    { key: 'moon', gloss: 'moon', freq: 0.6, images: [
        ['depicting', 'a crescent held in the fingers', 'hs=C pr=i fg=u loc=Hd'],
        ['depicting', 'a round disc rising', 'hs=O pr=f fg=u loc=Fh mov=up'],
        ['depicting', 'a thin curve drawn on the sky', 'hs=L pr=i fg=u loc=Hd size=s mov=across'],
    ] },
    { key: 'star', gloss: 'star', freq: 0.5, images: [
        ['depicting', 'points of light winking', 'hs=1 pr=b fg=u loc=Hd two=alt mov=up rep=2'],
        ['depicting', 'a spark flicked into the sky', 'hs=Pn pr=f fg=u loc=Fh mov=flick'],
        ['depicting', 'a glint, the fingers twinkling', 'hs=8 pr=f fg=u loc=Hd mov=wiggle'],
    ] },
    { key: 'rain', gloss: 'rain', freq: 0.6, images: [
        ['depicting', 'drops falling', 'hs=5 pr=d fg=d loc=N mov=down two=sym rep=2'],
        ['depicting', 'fingers pattering on the head', 'hs=4 pr=d fg=d loc=Hd mov=wiggle'],
        ['depicting', 'streaming down the face', 'hs=W pr=b fg=d loc=Ck mov=down'],
    ] },
    { key: 'night', gloss: 'night', freq: 0.6, images: [
        ['depicting', 'the sun going down behind the horizon', 'hs=Bb pr=d fg=f loc=N mov=down two=base ndhs=B'],
        ['action', 'the eyes closing', 'hs=V pr=b fg=u loc=Ey mov=close'],
        ['depicting', 'darkness drawn over the eyes', 'hs=B pr=b fg=i loc=Ey mov=down'],
    ] },
    { key: 'tree', gloss: 'tree', freq: 0.6, images: [
        ['depicting', 'forearm for the trunk, hand for the crown', 'hs=5 pr=b fg=u loc=N mov=twist two=base ndhs=A'],
        ['depicting', 'trunk and crown drawn with both hands', 'hs=5 pr=b fg=u loc=N mov=up two=sym'],
        ['depicting', 'the trunk traced upward, then the branches', 'hs=B pr=i fg=u loc=Ab mov=up then hs=5 pr=f fg=u loc=Fh mov=open'],
    ] },
    { key: 'fish', gloss: 'fish', freq: 0.6, images: [
        ['depicting', 'a fish swimming, the hand its tail', 'hs=B pr=i fg=f loc=N mov=across rep=2'],
        ['depicting', 'the gills opening at the cheek', 'hs=B pr=i fg=f loc=Ck mov=bend rep=2'],
        ['depicting', 'a fin cutting through the water', 'hs=B pr=i fg=f loc=N mov=out two=base ndhs=B'],
    ] },
    { key: 'bird', gloss: 'bird', freq: 0.6, images: [
        ['depicting', 'the beak opening and closing', 'hs=Pn pr=i fg=f loc=Mo mov=close rep=2'],
        ['depicting', 'wings flapping', 'hs=B pr=d fg=o loc=Sh two=sym mov=up rep=2'],
        ['depicting', 'a beak at the nose', 'hs=Pn pr=i fg=f loc=Ns con=touch'],
    ] },
    { key: 'dog', gloss: 'dog', freq: 0.6, images: [
        ['action', 'snapping the fingers to call it', 'hs=Pn pr=b fg=u loc=N mov=flick'],
        ['action', 'slapping the thigh to call it', 'hs=B pr=d fg=f loc=Ab con=tap rep=2'],
        ['depicting', 'floppy ears', 'hs=Bb pr=d fg=o loc=Ea mov=bend rep=2'],
    ] },
    { key: 'eye', gloss: 'eye', freq: 0.8, images: [
        ['pointing', 'point to the eye', 'hs=1 pr=b fg=f loc=Ey con=touch'],
        ['pointing', 'two fingers at the eye', 'hs=V pr=b fg=f loc=Ey con=touch'],
        ['pointing', 'a ring around the eye', 'hs=C pr=b fg=f loc=Ey mov=circle'],
    ] },
    { key: 'ear', gloss: 'ear', freq: 0.7, images: [
        ['pointing', 'point to the ear', 'hs=1 pr=b fg=f loc=Ea con=touch'],
        ['pointing', 'tug the lobe', 'hs=Pn pr=b fg=f loc=Ea con=touch'],
        ['depicting', 'a hand cupped as an ear', 'hs=C pr=b fg=u loc=Ea'],
    ] },
    { key: 'mouth', gloss: 'mouth', freq: 0.7, images: [
        ['pointing', 'circle the mouth', 'hs=1 pr=b fg=f loc=Mo mov=circle'],
        ['pointing', 'tap the lips', 'hs=1 pr=b fg=f loc=Mo con=tap'],
        ['depicting', 'an O at the lips', 'hs=O pr=b fg=f loc=Mo'],
    ] },
    { key: 'hand', gloss: 'hand', freq: 0.7, images: [
        ['pointing', 'pat the back of the other hand', 'hs=B pr=d fg=f loc=Hb con=tap two=base ndhs=B'],
        ['pointing', 'rub the palm', 'hs=B pr=u fg=f loc=Hp mov=across con=brush two=base ndhs=B'],
        ['depicting', 'the open hand turning', 'hs=5 pr=b fg=u loc=N mov=twist'],
    ] },
    { key: 'heart', gloss: 'heart', freq: 0.6, images: [
        ['depicting', 'a heart traced on the chest', 'hs=1 pr=b fg=i loc=Cs mov=circle'],
        ['pointing', 'a beating in the chest', 'hs=A pr=b fg=i loc=Cs con=tap rep=2'],
        ['depicting', 'the hand pressed flat on the heart', 'hs=Bb pr=b fg=i loc=Cs con=touch'],
    ] },
    { key: 'eat', gloss: 'eat', freq: 0.9, images: [
        ['action', 'food brought to the mouth', 'hs=Fo pr=b fg=u loc=Mo con=tap rep=2'],
        ['action', 'the jaw chewing', 'hs=C pr=b fg=i loc=Ch mov=close rep=2'],
        ['action', 'a spoon lifted to the lips', 'hs=Pn pr=u fg=u loc=Mo mov=bend'],
    ] },
    { key: 'drink', gloss: 'drink', freq: 0.9, images: [
        ['action', 'a cup tipped to the lips', 'hs=C pr=i fg=u loc=Mo mov=bend'],
        ['action', 'a sip from a small cup', 'hs=Y pr=i fg=u loc=Mo mov=bend'],
        ['action', 'pouring down the throat', 'hs=A pr=i fg=u loc=Nk mov=down'],
    ] },
    { key: 'sleep', gloss: 'sleep', freq: 0.8, images: [
        ['gesture', 'the cheek on a pillow of the hand', 'hs=B pr=i fg=u loc=Ck con=touch nm=head:tilt'],
        ['action', 'the eyes closing, the face drooping', 'hs=5 pr=b fg=u loc=Fh mov=down nm=head:tilt'],
        ['gesture', 'both palms as a pillow', 'hs=B pr=i fg=u loc=Ck two=sym con=touch nm=head:tilt'],
    ] },
    { key: 'see', gloss: 'see', freq: 1, images: [
        ['action', 'two fingers from the eyes out to the thing seen', 'hs=V pr=b fg=f loc=Ey mov=out'],
        ['action', 'one finger from the eye outward', 'hs=1 pr=b fg=f loc=Ey mov=out'],
        ['action', 'a ring at the eye, then looking out', 'hs=C pr=b fg=f loc=Ey mov=out'],
    ] },
    { key: 'hear', gloss: 'hear', freq: 0.8, images: [
        ['pointing', 'the hand cupped at the ear', 'hs=C pr=b fg=u loc=Ea'],
        ['pointing', 'a finger to the ear', 'hs=1 pr=b fg=f loc=Ea mov=twist'],
        ['pointing', 'a flat hand behind the ear', 'hs=B pr=f fg=u loc=Ea con=touch'],
    ] },
    { key: 'know', gloss: 'know', freq: 1, images: [
        ['metaphor', 'the mind is in the head: tap the brow', 'hs=B pr=b fg=i loc=Fh con=tap'],
        ['metaphor', 'a fingertip at the temple', 'hs=1 pr=b fg=i loc=Fh con=touch'],
        ['metaphor', 'a claw closing around a thought', 'hs=Cl pr=b fg=i loc=Fh mov=close'],
    ] },
    { key: 'give', gloss: 'give', freq: 0.9, images: [
        ['handling', 'an object passed from hand to hand', 'hs=Fo pr=d fg=f loc=N mov=out'],
        ['handling', 'palms up, offering', 'hs=B pr=u fg=f loc=N mov=out'],
        ['handling', 'both hands present something', 'hs=B pr=u fg=f loc=N two=sym mov=out'],
    ] },
    { key: 'come', gloss: 'come', freq: 1, images: [
        ['gesture', 'beckoning with one finger', 'hs=1 pr=u fg=f loc=N mov=in'],
        ['gesture', 'the palm draws toward the body', 'hs=B pr=u fg=f loc=N mov=in'],
        ['depicting', 'a person approaching', 'hs=1 pr=b fg=u loc=N mov=in two=base ndhs=1'],
    ] },
    { key: 'big', gloss: 'big', freq: 0.9, images: [
        ['depicting', 'hands spread wide apart', 'hs=5 pr=i fg=f loc=N two=sym mov=apart size=l'],
        ['depicting', 'L shapes spanning the width', 'hs=L pr=i fg=f loc=N two=sym mov=apart size=l'],
        ['depicting', 'bent hands holding a large thing', 'hs=Bb pr=i fg=f loc=N two=sym mov=apart size=l'],
    ] },
    { key: 'small', gloss: 'small', freq: 0.9, images: [
        ['depicting', 'a small gap between the hands', 'hs=B pr=i fg=f loc=N two=sym mov=together size=s'],
        ['depicting', 'thumb and finger measure a pinch', 'hs=Pn pr=b fg=f loc=N mov=close size=s'],
        ['depicting', 'hands drawing in close', 'hs=Bb pr=i fg=f loc=N two=sym mov=together'],
    ] },
    { key: 'good', gloss: 'good', freq: 1, images: [
        ['gesture', 'thumb up', 'hs=Ag pr=i fg=u loc=N mov=up size=s'],
        ['metaphor', 'it tastes good: from the lips outward', 'hs=B pr=b fg=u loc=Mo mov=out'],
        ['metaphor', 'a pat on the chest', 'hs=B pr=b fg=i loc=Cs con=tap'],
    ] },
    { key: 'bad', gloss: 'bad', freq: 1, images: [
        ['gesture', 'thumb down', 'hs=Ag pr=i fg=d loc=N mov=down size=s'],
        ['metaphor', 'a taste to spit out', 'hs=B pr=b fg=u loc=Mo mov=down nm=mouth:down'],
        ['metaphor', 'a wrinkled nose', 'hs=1 pr=b fg=f loc=Ns mov=twist nm=mouth:down'],
    ] },
    { key: 'warm', gloss: 'warm', freq: 0.7, images: [
        ['action', 'warm breath from the mouth', 'hs=C pr=b fg=f loc=Mo mov=out nm=mouth:blow'],
        ['depicting', 'fanning a heated face', 'hs=Bb pr=b fg=i loc=Ck mov=across rep=2'],
        ['depicting', 'warmth opening out of a held hand', 'hs=O pr=b fg=f loc=Mo mov=open'],
    ] },
    { key: 'cold', gloss: 'cold', freq: 0.7, images: [
        ['action', 'shivering, fists shaking', 'hs=A pr=i fg=u loc=Cs two=sym mov=shake'],
        ['action', 'arms hugged against the chill', 'hs=S pr=b fg=i loc=Sh two=sym mov=shake'],
        ['action', 'teeth chattering, fingers shaking', 'hs=5 pr=b fg=i loc=Cs mov=shake'],
    ] },
    { key: 'die', gloss: 'die', freq: 0.6, images: [
        ['depicting', 'a hand turned over and laid down', 'hs=B pr=d fg=f loc=N mov=twist'],
        ['depicting', 'a person lying down', 'hs=V pr=d fg=f loc=N mov=twist two=base ndhs=B'],
        ['depicting', 'a figure falling', 'hs=1 pr=b fg=u loc=N mov=down'],
    ] },
    { key: 'laugh', gloss: 'laugh', freq: 0.5, images: [
        ['action', 'the corners of the mouth drawn up', 'hs=1 pr=b fg=f loc=Mo mov=up rep=2 nm=mouth:open'],
        ['action', 'the belly shaking', 'hs=Bb pr=b fg=i loc=Ab mov=up rep=3 nm=mouth:open'],
        ['action', 'the cheeks pushed up', 'hs=V pr=b fg=i loc=Ck mov=up nm=mouth:open'],
    ] },
];

export const CONCEPT_KEYS = CONCEPTS.map((c) => c.key);
export const CONCEPT = Object.fromEntries(CONCEPTS.map((c) => [c.key, c]));
