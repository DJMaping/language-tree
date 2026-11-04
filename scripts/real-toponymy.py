"""
How Earth's towns are named, measured (4 Nov 2026, DJ: "make sure you use real
world cities and how they're named for all of this").

Reads GeoNames' list of every place of 500 people or more (cities500.txt,
https://download.geonames.org/export/dump/, CC BY 4.0) and, for sixteen naming
traditions whose elements are well known (English -ton "farmstead", German
-dorf "village", Turkish -koy "village", Chinese -kou "mouth", Arabic Kafr
"village", Malay Kampung "village" ...), splits each town's name into what it
is made of: a head (what kind of place: farmstead, fort, ford, hill ...), a
modifier (new, north, oak, wolf, king, a saint ...), or another shape (a saint's
name, "Upper X" after a bigger town, a family's or people's name). Then counts:

  - how often each shape and each kind of head turns up, by size of town
  - how few heads do most of the work (England's -ton alone, Germany's -dorf)
  - which modifiers go with which heads (oak with clearings, north with farmsteads)
  - how long names are, how often in two words, how often a name repeats

and writes data/real-toponymy.json, which js/engine/lexicon/placenames.js
names towns by. Element tables are the standard readings of each tradition's
commonest elements; a name none of them reads counts as opaque (an old name
worn past reading, a personal name, a borrowing), as it would to a map's reader.

  python scripts/real-toponymy.py <path to cities500.txt>
"""
import collections
import json
import re
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def W(s):
    """'ton:farmstead ham:homestead' -> [('ton', 'farmstead'), ...], longest first."""
    out = []
    for tok in s.split():
        form, cls = tok.split(':')
        for f in form.split('/'):
            out.append((f.replace('_', ' '), cls))
    return sorted(out, key=lambda x: -len(x[0]))


# The kinds of head, as js/engine/lexicon/placenames.js knows them.
SETTLEMENT = {'farmstead', 'village', 'homestead', 'house', 'fort', 'town', 'market', 'church', 'enclosure', 'place', 'dwelling', 'palace', 'mill', 'garden', 'camp', 'ruin'}
LANDSCAPE = {'clearing', 'field', 'ford', 'bridge', 'mouth', 'port', 'dam', 'hill', 'valley', 'stream', 'spring', 'island', 'bay', 'wood', 'rock', 'cape', 'gate', 'lake', 'marsh', 'shore', 'land', 'end', 'pass', 'plain'}

TRADITIONS = {
    'English': dict(cc={'GB'}, admin1={'ENG'}, final=W(
        'ton/tone:farmstead ham:homestead ley/leigh/lee:clearing bury/borough/brough/burgh:fort chester/caster/cester:fort '
        'ford:ford field:field by/bie:village thorpe/thorp/throp:village wick/wich/wych:dwelling worth/worthy/wardine:enclosure '
        'stead/sted/stow/stowe:place cote/cott/cot/hall/house:house don/dun/down/hill/ridge/side:hill den/dale/combe/coombe/bottom:valley '
        'well/wells:spring bourne/borne/burn/brook/beck/water:stream bridge/brigg:bridge mouth:mouth port/haven:port minster/church/kirk:church '
        'hurst/wood/holt/shaw/grove:wood mere/pool:lake marsh/moor/more:marsh ey/sey:island ness/head:cape ing/ings:people gate:gate '
        'castle/wall:fort land:land end:end green:field stone/cliff:rock hall/all/stoke/stock/oke:place heath/heth:field low/lowe/law/over/or:hill '
        'wold:wood toft/tofts:homestead street/eet:road hithe/hythe:port ditch/dyke/dike:dam'),
        before=W('new:new old/ald:old nor/north:north sut/sud/south:south east/eas/ast:east west/wes:west up/upper:upper nether/lower:lower '
                 'mid/middle:middle much/mickle/great:big little:small long:long brad/broad:broad high:high black/blake/blak:black white/whit:white '
                 'red/rad:red green/gren:green king/kings:title pres/prest/bishop:title charl/carl/chorl/knigh:people oak/ack/oke:tree ash:tree '
                 'elm:tree thorn:plant birch/birk:tree alder/aller:tree lind/apple/hazel/hasle/willow:tree broom/brom/fern/farn/rush:plant '
                 'bar/wheat/whea/what/rye/flax/hay:crop ox/swin/swine/ship/shep/skip/gat/goat/hors/hart/hert/buck/wolv/wolf/woolf/cran/crow/craw/bever/fish/gos/swan/bull/cow:animal '
                 'salt/stan/stone/stain/sand/chalk/clay/iron/gold:stuff mill:mill strat/stret/street:road kirk/church:church holy/holi:holy '
                 'mar/mere/water:water mor/moor:marsh cold/cald:cold fair:fair hil/hill/dun/down:hill clif/cliff:rock woot/wot/wood:wood'),
        quals=W('great:big little:small long:long upper:upper lower:lower nether:lower high:high north:north south:south east:east west:west '
                'new:new old:old middle:middle market:market kings:title bishops:title earls:title church:church kirk:church much:big'),
        links=[' upon ', ' on ', ' under ', ' in ', ' by ', ' next ', ' cum ', ' juxta ', ' le ', ' on the ']),
    'American': dict(cc={'US'}, final=W(
        'ton/town:town ville:town burg/burgh/boro/borough:town port:port field:field wood/woods:wood land:land dale:valley ford:ford '
        'mont:hill hill/hills:hill view:view side:hill brook:stream springs/spring:spring falls:stream creek:stream lake:lake '
        'bay:bay beach:shore haven:port grove:wood ridge:hill heights:hill park:garden city:town center:town crossing:ford junction:pass '
        'mills/mill:mill bridge:bridge harbor:port point:cape island:island valley:valley'),
        before=W('new:new old:old north:north south:south east:east west:west upper:upper lower:lower big:big little:small long:long '
                 'green:green white:white black:black red:red blue:blue gold:stuff silver:stuff rock/stone:stuff sand:stuff salt:stuff '
                 'oak:tree pine:tree cedar:tree elm:tree maple:tree ash:tree walnut:tree cherry:tree willow:tree birch:tree '
                 'elk:animal bear:animal deer:animal buffalo:animal eagle:animal fox:animal beaver:animal wolf:animal '
                 'spring:water lake:water river:water bay:water fair:fair pleasant:fair mount:hill glen:valley king:title'),
        quals=W('new:new old:old north:north south:south east:east west:west upper:upper lower:lower big:big little:small '
                'fort:fort mount:hill lake:lake saint:saint port:port'),
        links=[' on ', ' by ', ' at ']),
    'German': dict(cc={'DE', 'AT'}, final=W(
        'dorf/dorff/torf:village hausen/husen/haus/beuren/beuern/buren:house heim/hem:homestead ingen/ing:people burg:fort berg:hill '
        'bach/beck:stream feld/felde/kamp:field stadt/statt:town stedt/statt/stett/staett:place rode/roda/rade/reuth/reut/rath/rod:clearing '
        'hagen/hain:enclosure hof/hofen:farmstead leben:farmstead kirchen/kirch:church munster:church bruck/brucken/brugge:bridge '
        'furt/furth:ford au/aue:marsh born/brunn/bronn/brunnen:spring wald/holz/horst/loh:wood stein/fels:rock tal/thal:valley '
        'see:lake munde:mouth hafen:port damm:dam weiler/wil/weil:village markt:market garten:garden muhle/muhlen:mill '
        'wiesen/wiese/moor/bruch/ried/mar:marsh werder/worth/woerth:island grund:valley eck/egg/horn:cape itz/witz:people ow/in:of '
        'ach/aha:stream scheid/schied:hill walde/lohe:wood roth/rot:clearing zell/zella/celle:church wang/wangen:field wik:bay by:village um:homestead hude:port hardt/hart:wood'),
        before=W('neu/neuen:new alt/alten:old gross/grossen/gros:big klein:small ober/hoch/hohen/hohe:upper unter/nieder:lower mittel:middle '
                 'nord/norden:north sud/suder:south ost/oster:east west:west weiss/weissen/weis:white schwarz/schwarzen:black rot/roth/roten:red '
                 'grun/grunen:green blau:blue gold:stuff salz/sulz:stuff eisen:stuff stein:stuff sand:stuff konigs/konig/kaisers:title '
                 'bischofs/herren/pfaffen/monch/monchen:title frauen/heilig/heiligen:holy kirch/kirchen:church eich/eichen:tree buch/buchen:tree '
                 'birk/birken:tree lind/linden:tree erl/erlen:tree esch/eschen:tree tann/tannen/fichten:tree hasel:tree dorn:plant '
                 'wolf/wolfs:animal baren:animal hirsch:animal ross:animal ochsen:animal schaf:animal gans:animal adler:animal fisch:animal '
                 'kranich/raben:animal wasser/brunn:water lang/langen:long breit/breiten:broad tief:deep kalt:cold warm:warm schon/schonen:fair '
                 'frei:free sonnen:sun muhl/muhlen:mill burg:fort hof:farmstead berg:hill'),
        quals=W('neu:new alt:old gross:big klein:small ober:upper unter:lower nieder:lower hohen:high mittel:middle bad:spring '
                'sankt:saint st:saint markt:market'),
        links=[' am ', ' an der ', ' an ', ' ob der ', ' im ', ' bei ', ' auf ', ' vor ', ' in ', ' unter ']),
    'Dutch': dict(cc={'NL'}, final=W(
        'dam:dam wijk/wyk:village dorp:village drecht/trecht/recht:ford broek/veen/meer:marsh horst/hout/loo/lo:wood hoven/hof:farmstead '
        'heim/hem/um:homestead sum/huizen/huis:house dijk/zijl:dam berg/bergen/donk:hill haven:port kerk/kerke:church rode/rade:clearing '
        'waard/weerd/werd:island land:land veld:field dal:valley zand:shore burg:fort brug/brugge:bridge poort:gate beek:stream '
        'hoek/oord:place hoorn:cape molen:mill polder:land sel/zele/buren:house rooi:clearing haar/terp:hill wolde/wold:wood borg:fort heide:field '
        'ven:marsh weg:road kamp:field mond/muiden:mouth sluis:dam schans:fort stad:town kapelle:church gem:homestead'),
        before=W('nieuw/nieuwe:new oud/oude:old groot/grote:big klein:small hoog/hooge:high neder/neer:lower noord:north zuid:south oost:east '
                 'west:west wit/witte:white zwart:black rood:red groen:green konings:title heilig:holy sint:saint eik:tree beek:water '
                 'zand:stuff berg:hill'),
        quals=W('nieuw:new oud:old groot:big klein:small hoog:high noord:north zuid:south oost:east west:west sint:saint'),
        links=[' aan ', ' aan de ', ' op ', ' bij ', ' in ']),
    'Scandinavian': dict(cc={'SE', 'NO', 'DK'}, final=W(
        'by/bye:village torp/trup/drup/rup/strup:village stad/sta/sted/stad:place vik/vika/vig:bay holm/oy/ey:island berg/bjerg:hill '
        'borg:fort koping/kobing:market sund/fjord:bay dal/dalen:valley hamn/havn:port strand:shore nas/nes/naes:cape heim/hem/um:homestead '
        'land:land aker/akra:field rud/rod/ryd/ruda:clearing lund/hult/skog:wood saeter/seter/sater:farmstead tuna/tun:enclosure '
        'kirke/kyrka:church bro:bridge os:mouth sjo:lake fors:stream hus:house'),
        before=W('ny/nya/nye:new gammel/gamla:old stor/store/stora:big lill/lille/lilla:small ovre/over:upper nedre:lower nord/norr/norre:north '
                 'sor/soder/syd/sonder:south ost/oster:east vest/vaster/vester:west hvid/vit/kvit:white svart/sort:black rod:red gron:green '
                 'kongs/kungs/konge:title bisp/biskops/prest/prast:title ek/eke:tree ask:tree bjork:tree lind:tree asp:tree gran:tree '
                 'hassel:tree ulv:animal hjort:animal okse/ox:animal orn:animal hest:animal sten/stein:stuff salt:stuff sand:stuff '
                 'kirke/kyrk:church sol:sun'),
        quals=W('ny:new nya:new gamla:old gammel:old stora:big store:big lilla:small lille:small ovre:upper nedre:lower norra:north sodra:south '
                'ostra:east vastra:west'),
        links=[' i ', ' pa ', ' ved ']),
    'French': dict(cc={'FR'}, final=W(
        'ville:town court:farmstead mont:hill val:valley bourg:fort fontaine:spring pont:bridge chatel:fort ac/at/ay/ey/ieu:estate '
        'mesnil/menil:house plessis:enclosure roche/roque:rock bois:wood champ/champs:field igny/igne/gny/gne/ignac/ignan:estate '
        'eres/ieres:plant heim:homestead ans/ange/anges:people bec:stream beuf:house tot:homestead fleur:bay'),
        initial=W('croix:holy chapelle/lachapelle:church saint/sainte/st/ste:saint ville/villeneuve/villefranche/villers/villiers/villar:town chateau/castel:fort mont:hill '
                  'val:valley pont:bridge port:port fontaine/fontaines:spring bourg:town roche/roque/rocher:rock bois:wood plessis:enclosure '
                  'mesnil/menil:house champ/champs:field moutier/moutiers/montier:church abbaye:church eglise:church'),
        before=W('neuf/neuve/neuvy/neu:new vieux/vieille:old grand/grande:big petit/petite:small haut/haute:upper bas/basse:lower '
                 'blanc/blanche:white noir/noire:black rouge/roux:red vert/verte:green chene/chesnay/fresne/fresnay/aulnay/aulne/noyer/pommier:tree '
                 'epinay/epine:plant loup:animal cerf:animal sable:stuff roi/roy:title comte:title eveque:title bel/belle/beau:fair mont:hill'),
        after=W('neuf/neuve/neuve:new vieux/vieil/vieille:old grand/grande:big petit/petite:small haut/haute:upper bas/basse:lower '
                'blanc/blanche:white noir/noire:black rouge:red vert/verte:green franche/franc:free roy/roi:title'),
        links=[' sur ', ' les ', ' lez ', ' en ', ' sous ', ' de ', ' du ', ' des ', ' la ', ' le ', ' aux ', ' au ']),
    'Spanish': dict(cc={'ES', 'MX', 'CO', 'AR', 'PE', 'CL', 'VE'}, persons={
        'jose', 'juan', 'pedro', 'emiliano', 'benito', 'francisco', 'miguel', 'lazaro', 'ignacio', 'vicente', 'manuel', 'venustiano', 'alvaro', 'general',
        'doctor', 'coronel', 'presidente', 'gral', 'ingeniero', 'licenciado', 'profesor', 'carlos', 'antonio', 'luis', 'adolfo', 'emilio', 'pablo', 'ricardo',
        'gustavo', 'felipe', 'guillermo', 'justo', 'valentin', 'mariano', 'nicolas', 'agustin', 'rafael', 'jesus', 'maria', 'leandro'}, final=W(
        'tepec/tepeque:hill tlan/titlan/tla:place apan/pan:stream co:place cingo/tzingo:place edo/eda/edas/edos:wood'),
        initial=W('san/santa/santo/sao/santiago:saint villa/villanueva/villafranca/villar:town puerto:port fuente/fuentes:spring pozo/pozos:spring '
                  'rio:stream valle:valley monte/cerro/sierra/loma/lomas:hill torre/torres/castillo/castro:fort ciudad:town pueblo:village '
                  'rancho/hacienda/ejido/granja:farmstead colonia:village llano/llanos/campo/campos/vega:field playa:shore laguna/lago:lake '
                  'isla:island puente:bridge vado:ford barranca/canada/barrio:valley arroyo:stream palma/palmas/encino/encinos/roble/pino/pinos/alamo/alamos/olivar/nogal/nogales:tree '
                  'cruz:holy guadalupe/concepcion/asuncion/trinidad/dolores/rosario/remedios/soledad/esperanza/paz/victoria/providencia/libertad/union/progreso/independencia:virtue'),
        before=W('nuevo/nueva:new viejo/vieja:old villa:town'),
        after=W('nuevo/nueva:new viejo/vieja:old alto/alta:upper bajo/baja:lower grande:big chico/chica:small real:title blanco/blanca:white '
                'negro/negra:black rojo/roja/colorado/colorada:red verde:green hermosa/hermoso:fair'),
        links=[' de ', ' del ', ' de la ', ' de los ', ' de las ']),
    'Russian': dict(cc={'RU', 'UA', 'BY'}, final=W(
        'grad/gorod/horod/hrad:fort sk/ske/skiy/skoye/skaya/sky:of polis/pol/opol:town ovo/evo/ino/yno/ovka/evka/ivka/yivka/ovskiy/ov/ev/in/yn/ova:of '
        'ichi/ychi/itsy/ytsi/tsy/tsi:people sloboda:village selo/sela:village gora/hora:hill reka/richka:stream les/lis:wood pole:field '
        'brod:ford most:bridge ozero/ozersk/ozyorsk:lake ostrov:island kamen/kamin:rock zavod:mill dar:place yar:valley '
        'oye/oe/aya/yy/yi/ye/ne/ve/ka/ki/ky/kha/ets/ok/ik:of'),
        initial=W('ust:mouth'),
        before=W('novo/novaya/novyy/novyi/nova/novi/novy:new staro/staraya/staryy/stara/stary:old velik/bolsh/velyka/velyki/veliki:big '
                 'mal/malaya/malyy/mala/maly:small verkhne/verkhniy/verkhnyaya/verkhnya/verkhni:upper nizhne/nizhniy/nizhnyaya/nyzhnya/nyzhni:lower '
                 'sredne:middle severo:north yuzhno:south vostoch:east zapad:west bel/belo/bila/bilo/bely/belaya:white chern/cherno/chorno:black '
                 'krasn/krasno/krasny:red zelen/zeleno:green zhovt/zholt:yellow zlat/zolot/zoloto:stuff serebr/sol/soli/kamen/kamyan/pesch/pisk:stuff '
                 'dub/dubov/dubro:tree berez/beryoz/bereza:tree lip/lyp:tree sosn:tree olkh/vilkh:tree yablon/vishn/orekh/horikh:tree '
                 'volch/vovch/medved/orl/gus/lebed/zhuravl/bobr/kon:animal tsar/knyaz:title svyat/sviat/spas/troits/voskres/bogorod/nikol/mykol/blagovesh:holy '
                 'pervo/pervomay/oktyabr/sovet/komsomol/lenin/kirov/pobed/druzhb/mir:commemorative glub/hlyb:deep dolg/dovh:long shirok:broad '
                 'kholod:cold tepl:warm sukh:dry vod/vody:water rech:water ozer:water gor/hor:hill les/lis:wood brod:ford most:bridge mlyn/melnich:mill'),
        quals=W('novaya:new novyy:new novyi:new nova:new novi:new staraya:old staryy:old stara:old staryi:old velikiy:big velyka:big velykyi:big '
                'malaya:small malyy:small mala:small malyi:small verkhniy:upper verkhnya:upper verkhni:upper nizhniy:lower nyzhnya:lower nyzhni:lower '
                'bila:white belaya:white krasnyy:red krasnyi:red'),
        links=[' na ', ' nad ', ' pod ']),
    'Polish-Czech': dict(cc={'PL', 'CZ', 'SK'}, final=W(
        'ow/owo/ew/ewo/in/yn/ov/ova/ovo/any/any:of ice/owice/ewice/ovice/ovce/ce:people gard/grod/hrad/grad:fort brzeg/breh:shore gora/hora/hory:hill '
        'las/les:wood pole/polie:field most:bridge brod:ford wies/ves:village wola:village dwor/dvur:farmstead lazy:clearing poreba:clearing '
        'ostrow/ostrov:island kamien/kamen:rock sko:of'),
        before=W('nowy/nowa/nowe/novy/nova/nove/nowo/novo:new stary/stara/stare/staro:old wielk/velk:big maly/mala/male/maly:small '
                 'gorny/gorna/gorne/horni/horny:upper dolny/dolna/dolne/dolni:lower bial/bia/bil/bel:white czarn/cern:black czerwon/cerven:red '
                 'zielon/zelen:green dab/dabrow/dubn/dub:tree brzez/brzoz/brez/bric:tree lip:tree sosn:tree jablon/jablon:tree '
                 'wilcz/vlk/koz/kon/orl/ges/hus:animal krol/kral/ksiez/knez/biskup:title swie/svat/svaty:holy kamien/kamen/piask/pisek/sol/zlot/zlat:stuff'),
        quals=W('nowy:new nowa:new nowe:new novy:new nova:new nove:new stary:old stara:old stare:old wielki:big wielka:big velke:big velky:big '
                'maly:small mala:small male:small gorny:upper gorna:upper horni:upper dolny:lower dolna:lower dolni:lower'),
        links=[' nad ', ' pod ', ' na ', ' u ']),
    'Turkish': dict(cc={'TR'}, final=W(
        'koy/koyu:village kent:town sehir:town hisar/hisari/kale/kalesi:fort pinar/pinari/bulak/bunar/kuyu/kuyusu:spring su/suyu/cay/cayi:stream '
        'dere/deresi:valley tepe/tepesi/dag/dagi/tas:hill ova/ovasi/yayla/alan:field gol/golu:lake ada/adasi:island kopru/koprusu:bridge kaya:rock '
        'pazar/pazari:market liman:port yurt:homestead oba:camp oren:ruin belen/bogaz:pass burun:cape orman:wood cami/kilise:church han:house '
        'saray:palace ler/lar:people li/lu/lik/luk:having ce/ca/cik/cuk:small basi/bas:end konak:house bel/beli:pass bag/bagi:garden burnu:cape '
        'agac/agaci:wood cesme/cesmesi:spring harman/yazi:field iye/ye:of abat:town'),
        before=W('yeni:new eski:old buyuk:big kucuk:small yukari:upper asagi:lower orta:middle kuzey:north guney:south dogu:east bati:west '
                 'ak:white kara:black kizil:red yesil:green gok:blue sari:yellow boz:grey altin/demir/gumus/tuz/tas/kum:stuff su/gol:water '
                 'cam/mese/kavak/sogut/ceviz/elma/armut/dut/incir/zeytin/cinar/ardic:tree kurt/ayi/kartal/geyik/koyun/keci/okuz:animal '
                 'sultan/bey/han/pasa:title haci/seyh/dervis/pir:holy uzun:long genis:broad derin:deep soguk:cold sicak/ilica:warm guzel:fair '
                 'bag/bugday/arpa/pamuk:crop gul:plant degirmen:mill kuyu:water'),
        quals=W('yeni:new eski:old buyuk:big kucuk:small yukari:upper asagi:lower orta:middle'),
        links=[]),
    'Arabic': dict(cc={'EG', 'SY', 'IQ', 'JO', 'LB', 'MA', 'DZ', 'TN', 'LY', 'SA', 'YE', 'PS', 'SD', 'OM', 'AE'}, initial=W(
        'kafr/kfar/kafar:village mit/minyat/nazlat/izbat/ezbet/douar/qaryat/karia:village bir/bi\'r/bir:spring ayn/ain/aain/ayoun/uyun/hammam:spring '
        'ras/ra\'s:cape tall/tell/tal/kawm/kom:hill dayr/deir/zawiyat/zaouia/zaouiet/jami:church bani/beni/bni/awlad/ouled/oulad:people '
        'qasr/ksar/hisn/qalat/qal\'at/kalaat/burj/bordj:fort bab:gate suq/souk/sok:market madinat/medina:town mina/marsa/mersa:port jisr:bridge '
        'wadi/oued:valley jabal/jebel/djebel:hill bayt/beit/dar:house khirbat/khirbet:ruin sidi/sayyidi:saint shaykh/cheikh:holy abu/abou/umm/oum:of '
        'mahallah/mahalla:place'),
        final=W('iyah/iyyah/iyya/iya/iye/iyeh:of'),
        after=W('jadida/jadid/jadidah:new qadima/qadim/qadimah:old kabir/kabira/kubra/kabirah:big saghir/saghira/sughra/saghirah:small '
                'ulya/fawqa/fawqani:upper sufla/tahta/tahtani:lower abyad/bayda/bayda\':white aswad/sawda:black ahmar/hamra/hamra\':red '
                'akhdar/khadra:green sharqi/sharqiyah/sharqiya/shirqi:east gharbi/gharbiyah/gharbiya:west shamali/bahri:north janubi/qibli:south '
                'zaytun/nakhl/nakhil/tin/rumman:tree'),
        links=[]),
    'Persian': dict(cc={'IR', 'AF'}, final=W(
        'abad:town shahr:town kand/kan:village dasht:plain kuh:hill rud:stream ab:stream bagh:garden gerd/jerd/gird/kord:town sar:place '
        'deh:village chal:valley khaneh:house'),
        initial=W('deh/dehe:village qaleh/qal\'eh/kalateh/qal\'ah:fort chah:spring cheshmeh/chashmeh:spring bagh:garden pol:bridge '
                  'bandar:port shahrak/shahr:town kahriz/qanat:spring tappeh:hill kuh:hill emamzadeh/imamzadeh:holy'),
        before=W('now/nau:new kohneh:old bozorg:big kuchak:small bala:upper pain:lower sefid/safid:white siah/siyah:black sorkh/surkh:red '
                 'sabz:green zard:yellow shah/amir/mir/khan:title molla/emam/imam/sheykh:holy hosein/hossein/husain/hasan/ali/mohammad/mohamad/ahmad/mahmud/reza/karim/rahim/qasem/jafar/ja\'far/abbas/hamid/fath/rafi/safi/sharif/nasr/nasir/yusef/esma:person '
                 'gol:plant anar/bid/chenar/sib/angur/khorma/pesteh:tree gav/asb/shir/gorg/ahu:animal namak/sang/khak:stuff ab:water'),
        after=W('now/nau:new kohneh:old bozorg/olya:big kuchak/sofla:small bala:upper pain:lower'),
        links=[]),
    'Indic': dict(cc={'IN', 'PK', 'BD', 'NP'}, final=W(
        'pur/pura/puram/pore/puri:town abad:town nagar/nagaram:town garh/gadh/garhi/kot/kota/kottai/durg:fort ganj/bazar/hat:market '
        'halli/palli/palle/palayam/padu/pet/peth/ur/uru/gaon/gam/gram/grama/wadi/wada/vadi/khera/khed/kheda/dih/di/pada:village '
        'sar/tal/kund/kulam/eri:lake ghat:ford bagh:garden patnam/pattinam/patna/bandar:port giri/pahar/malai/betta:hill van/vanam:wood '
        'nadi/puzha:stream kshetra/dham/tirtha:holy patti/pattu/hatti:village kara:shore kere:lake ghar:house than/sthan:place nad/nadu:land '
        'wal/wala:of mangalam:fair'),
        after=W('khurd:small kalan:big buzurg:big'),
        before=W('ram/rama/shiv/shiva/siva/krishna/kishan/hari/lakshmi/laxmi/durga/hanuman/ganesh/sita/gopal/govind/narayan/bhagwan/dev/deo/deva/indra/vishnu/kali/devi/mahadev/jagannath:holy '
                 'muhammad/mohammad/ahmad/ahmed/ali/hasan/husain/hussain/rahim/karim/aurang/firoz/jahan/akbar/shah/khan:person '
                 'raja/rai/raj/rani/nawab/sultan/badshah/maharaj/rajgarh:title nav/nava/naya/nai/new:new purana/puran/jun:old bara/bada/bari/bado/maha/mahe:big '
                 'chhota/chota/chhoti/chik/chikka/chinna/chinn:small uttar:north dakshin:south purva/purba:east paschim:west lal:red kala:black '
                 'safed/sufaid/shwet/dhaula/dhauli:white sona/hira/moti:stuff ganga/jal/pani/nadi:water amb/aam/pipal/peepal/bargad/neem/nim/imli/bel/tad/tal:tree '
                 'hathi/gai/mor/hiran/machli/sher/singh:animal chandra/chand/surya/suraj:sun'),
        links=[]),
    'Chinese': dict(cc={'CN', 'TW'}, pinyin=True, final=W(
        'zhou:town cheng:town jing:town zhen:town cun:village zhuang:village tun:village ying:camp bu/pu:fort zhai/bao:fort kou:mouth guan:pass '
        'qiao:bridge jin:ford du:ford he/jiang/xi/chuan/shui:stream hu/chi/tang:lake shan/ling/feng/ling/gang/tai/qiu:hill wan/ao:bay dao:island '
        'tan/quan:spring yuan/ping/ba:plain ze:marsh dian/ji/shi:market si/miao:church men:gate lou:fort lin:wood yan:rock tou:end '
        'yang/yin:shore gou/xia:valley jie:road hai:lake sha:shore chang:field'),
        before=W('dong:east xi:west nan:south bei:north zhong:middle shang:upper xia:lower da:big xiao:small xin:new lao/jiu:old bai:white '
                 'hei:black hong/chi:red qing/lü/lu:green huang:yellow jin:stuff tian:holy long:animal feng:animal ma/niu/yang/lu/hu/he/ji/yu:animal '
                 'shan:hill shi:stuff song/liu/tao/li/sang/zhu/mei/yang:tree an/ping/kang/fu/le/yong/chang/tai/guang/shou/ning/xing/wan/xiang/he/hua/fu:fair '
                 'wang/zhang/chen/zhao/wu/sun/guo/gao/luo/zheng/liang/xie/han/deng/cao/peng/zeng/pan/cai/ye/wei/su/ding/ren/shen/yao/fang/liao/xu/zhu/yuan:person'),
        links=[]),
    'Japanese': dict(cc={'JP'}, drop_last={'shi', 'ku', 'gun'}, final=W(
        'kawa/gawa:stream yama:hill shima/jima:island saki/zaki:cape hara/wara/bara/no:plain ta/da:field oka:hill sawa/zawa:marsh hama:shore '
        'ura:bay minato/tsu/zu:port hashi/bashi:bridge ichi/ichiba:market machi/cho:town mura:village jo:fort dera/tera:church mori:wood '
        'tani/dani/ya:valley ishi/iwa:rock izumi:spring ike/numa:lake mine:hill moto:place kubo:valley guchi/kuchi:mouth gata/kata:bay sato:village '
        'seki/zeki:gate tomari:port nai/betsu/pets:stream suka/zuka/dai:hill umi/nada:bay se:ford'),
        before=W('kita:north minami:south higashi:east nishi:west naka:middle kami:upper shimo:lower shin/nii:new furu:old o/oo/ou:big ko:small '
                 'taka:high naga:long hiro:broad fuka:deep kuro:black shira/shiro:white aka:red ao:green kiyo:fair matsu/sugi/sakura/kashiwa/kuri/ume/kaki/momo/take/kiri/hinoki:tree '
                 'kuma/tsuru/kame/uma/washi/shika/tori:animal kawa/mizu:water yama:hill ishi/iwa:stuff fuku/toyo/yoshi/kotobuki/sakae:fair hachi/san/mi/ichi/futa/yotsu/go/roku:number '
                 'miya/tera/kami:holy'),
        links=[]),
    'Malay': dict(cc={'ID', 'MY', 'BN'}, initial=W(
        'kota:town kampung/kampong/desa/dusun/krajan:village sungai/kali/air/ayer/banyu/way:stream bukit/gunung/gunong:hill pulau/pulo:island '
        'tanjung/tanjong:cape kuala/muara/muaro:mouth teluk/telok:bay batu/watu:rock padang/sawah/ladang/tegal:field bandar/labuhan/pelabuhan/pangkalan:port '
        'pekan/pasar:market pasir:shore tanah:land lubuk:lake simpang:pass rantau:shore karang:rock sumber/umbul/mata:spring wono/alas/hutan:wood '
        'suka/suko/sido/sri/jaya:fair pondok:house dukuh:village'),
        final=W('rejo/arjo/harjo/sari/jaya/mulyo/mulya/makmur/agung/asri/wangi/raharjo/mukti:fair krajan:village'),
        after=W('baru/anyar/enggal:new lama:old besar/gede/ageng:big kecil/cilik:small tengah:middle hulu/ulu/hilir/hilir:upper '
                'utara/lor:north selatan/kidul:south timur/wetan:east barat/kulon:west putih/putih:white hitam/ireng:black merah/abang:red hijau/ijo:green '
                'kuning:yellow tinggi:high panjang/dawa:long indah/asri:fair jaya/rejo/arjo/harjo/makmur/mulyo/mulya/sari/agung/maju/sejahtera/raharjo/mukti/wangi:fair'),
        fused_initial=True,
        links=[]),
}

# Each tradition's grammar, so a language is named like the Earth traditions nearest it in build:
# adjective before or after its noun, possessor before or after, and how its words are made.
TYPOLOGY = {
    'English': ('AdjN', 'GenN', 'fusional'), 'American': ('AdjN', 'GenN', 'fusional'), 'German': ('AdjN', 'GenN', 'fusional'),
    'Dutch': ('AdjN', 'GenN', 'fusional'), 'Scandinavian': ('AdjN', 'GenN', 'fusional'), 'French': ('NAdj', 'NGen', 'fusional'),
    'Spanish': ('NAdj', 'NGen', 'fusional'), 'Russian': ('AdjN', 'NGen', 'fusional'), 'Polish-Czech': ('AdjN', 'NGen', 'fusional'),
    'Turkish': ('AdjN', 'GenN', 'agglutinative'), 'Arabic': ('NAdj', 'NGen', 'fusional'), 'Persian': ('NAdj', 'NGen', 'agglutinative'),
    'Indic': ('AdjN', 'GenN', 'fusional'), 'Chinese': ('AdjN', 'GenN', 'isolating'), 'Japanese': ('AdjN', 'GenN', 'agglutinative'),
    'Malay': ('NAdj', 'NGen', 'isolating'),
}

ARTICLES = {'den', 'het', 'ter', 'ten', 'de', 'al', 'el', 'an', 'ar', 'as', 'ash', 'at', 'ath', 'ad', 'adh', 'az', 'ay', 'aj', 'the', 'le', 'la', 'les', 'l', 'los', 'las', 'lo', 'il', 'o', 'a', 'e'}
SAINTS = {'saint', 'sainte', 'st', 'ste', 'san', 'santa', 'santo', 'sankt', 'sint', 'sidi', 'sao', 'sant', 'svyati', 'sveti', 'sw'}

# Chinese pinyin syllables, for cutting a name into them
_INIT = '(?:zh|ch|sh|[bpmfdtnlgkhjqxrzcsyw])?'
_FIN = '(?:iang|iong|uang|ueng|ang|eng|ing|ong|ian|iao|uai|uan|ue|un|ua|uo|ui|ia|ie|iu|in|ai|ei|ao|ou|an|en|er|a|o|e|i|u|v)'
PINYIN = re.compile(f'{_INIT}{_FIN}')
VIRTUE = set('an ping kang fu le yong chang tai guang shou ning xing long xiang he hua shun sheng feng ji ming de hui jia mei xin rong wan qing'.split())


def norm(s):
    s = s.replace('ı', 'i').replace('ł', 'l').replace('ø', 'o').replace('æ', 'ae').replace('œ', 'oe').replace('ß', 'ss').replace('đ', 'd').replace('ð', 'd').replace('þ', 'th')
    s = ''.join(c for c in unicodedata.normalize('NFKD', s) if not unicodedata.combining(c))
    s = re.sub(r"[`'’‘ʼʻ]", '', s.lower())
    s = re.sub(r'[-–]', ' ', s)
    s = re.sub(r'[^a-z ]', ' ', s)
    return re.sub(r'\s+', ' ', s).strip()


def syllables(word):
    """A pinyin word cut into syllables, longest first from the left; None if it doesn't cut."""
    out, i = [], 0
    while i < len(word):
        best = None
        for m in PINYIN.finditer(word, i):
            if m.start() != i:
                break
            best = m
            break
        if not best:
            return None
        # (prefer a cut that leaves the rest cuttable: xian before xi'an, unless that strands a vowel)
        end = best.end()
        while end > i + 1 and end < len(word) and not PINYIN.match(word, end):
            end -= 1
        out.append(word[i:end])
        i = end
    return out


def prefix_class(stem, table):
    for form, cls in table:
        if stem.startswith(form) and len(form) >= 2:
            return cls, form
    return None, None


def classify(name, tr):
    """What a real town's name is made of, as the tradition's map-reader would see it."""
    n = norm(name)
    if not n:
        return None
    linked = False
    for ln in tr.get('links', []):
        if ln in f' {n} ' and not n.startswith(ln.strip() + ' '):
            n = f' {n} '.split(ln, 1)[0].strip() or n
            linked = True
            break
    words = [w for w in n.split() if w not in ARTICLES] or n.split()
    if len(words) > 1 and words[-1] in tr.get('drop_last', ()):
        words = words[:-1]
    out = {'words': len(n.split()), 'linked': linked, 'len': len(n.replace(' ', ''))}
    quals = dict(tr.get('quals', []))
    after = tr.get('after', [])
    # a person's name, as the Americas name towns after their heroes: Emiliano Zapata, Lazaro Cardenas
    if len(words) > 1 and words[0] in tr.get('persons', ()):
        return {**out, 'shape': 'person'}
    # a saint's name
    if words[0] in SAINTS and len(words) > 1:
        return {**out, 'shape': 'saint', 'head': 'church', 'mod': 'holy'}
    # a qualifier before a town's name: Great Snoring, Neu Wulmstorf, Yeni Foca
    if len(words) > 1 and words[0] in quals:
        rest = classify(' '.join(words[1:]), {**tr, 'links': []})
        return {**out, 'shape': 'again', 'qual': quals[words[0]], 'base': rest and rest.get('shape')}
    # head-first: Kafr X, Kampung Baru, Villanueva de X, Saint-X
    for form, cls in tr.get('initial', []):
        w0 = words[0]
        fused = tr.get('fused_initial') and w0.startswith(form) and len(w0) - len(form) >= 3
        if w0 == form or fused:
            rest = words[1:] if w0 == form else [w0[len(form):]] + words[1:]
            if cls == 'saint':
                return {**out, 'shape': 'saint', 'head': 'church', 'mod': 'holy'}
            if not rest:
                return {**out, 'shape': 'simplex', 'head': cls, 'form': form}
            mod, _ = prefix_class(rest[-1], after)
            if mod is None:
                mod, _ = prefix_class(rest[0], after)
            # (a head and a known word after it: Kota Baru; a head and a name: Kafr Saqr)
            return {**out, 'shape': 'compound', 'head': cls, 'form': form, 'mod': mod or 'name'}
    # a name and a qualifier after it, head-first: Semanding Barat, Al Mahallah al Kubra
    if len(words) > 1 and after:
        mod, _ = prefix_class(words[-1], after)
        if mod:
            return {**out, 'shape': 'again', 'qual': mod, 'base': None}
    # head-last: Ox-ford, Yeni-koy, Bei-jing
    last = words[-1]
    final = tr.get('final', [])
    before = tr.get('before', [])
    if tr.get('pinyin'):
        syl = syllables(last)
        if syl and len(syl) >= 2:
            heads = dict(final)
            head = heads.get(syl[-1])
            if syl[-2] == 'jia' and len(syl) >= 3:
                return {**out, 'shape': 'compound', 'head': head or 'village', 'form': syl[-1], 'mod': 'people'}
            mods = dict(before)
            mod = mods.get(syl[0])
            # (two good words and no head: Yongning "lasting peace", Fushou "fortune, long life")
            if syl[0] in VIRTUE and syl[-1] in VIRTUE:
                return {**out, 'shape': 'compound', 'head': 'fair', 'form': syl[-1], 'mod': 'fair'}
            if head:
                return {**out, 'shape': 'compound', 'head': head, 'form': syl[-1], 'mod': mod or 'name'}
            return {**out, 'shape': 'opaque', 'mod': mod}
        return {**out, 'shape': 'opaque'}
    for form, cls in final:
        if last.endswith(form) and len(last) - len(form) >= 2 and (len(form) >= 3 or len(last) - len(form) >= 3):
            stem = last[: -len(form)]
            if cls in ('of', 'people', 'having', 'estate'):
                mod, _ = prefix_class(stem, before)
                return {**out, 'shape': 'people' if cls == 'people' else 'possessive', 'head': cls, 'form': form, 'mod': mod or 'name'}
            mod, mform = prefix_class(stem, before)
            if mod is None and len(words) > 1:
                mod, mform = prefix_class(words[-2], before)
            # (Accrington: the -ing people's farmstead)
            if mod is None and stem.endswith('ing') and len(stem) > 4:
                mod = 'people'
            return {**out, 'shape': 'compound', 'head': cls, 'form': form, 'mod': mod or 'name'}
        if last == form:
            mod, _ = prefix_class(words[-2], before) if len(words) > 1 else (None, None)
            return {**out, 'shape': 'compound' if mod else 'simplex', 'head': cls, 'form': form, 'mod': mod}
    mod, _ = prefix_class(last, before)
    return {**out, 'shape': 'opaque', 'mod': mod}


def band(rank, count):
    f = rank / max(1, count)
    return 'largest' if f <= 0.02 else 'large' if f <= 0.10 else 'middle' if f <= 0.40 else 'small'


# Settler countries and the lands their settlers came from: how many towns carry a homeland town's name
# (Boston, Perth, Córdoba) or that name made new (New Plymouth, Nuevo Laredo). Germany against Britain and
# Italy against Spain are the controls: what matches by chance (0.1% and 0.8%).
SETTLERS = {'anglo': {'US': ['GB', 'IE', 'DE', 'NL', 'FR', 'ES'], 'CA': ['GB', 'IE', 'FR'], 'AU': ['GB', 'IE'], 'NZ': ['GB', 'IE']},
            'latin': {'AR': ['ES', 'IT'], 'MX': ['ES'], 'CL': ['ES'], 'BR': ['PT']}}
NEW_WORDS = ('new ', 'nueva ', 'nuevo ', 'nova ', 'novo ', 'nouvelle ', 'nouveau ', 'nieuw ', 'neu ')


def transfers(path):
    rows = collections.defaultdict(list)
    for line in open(path, encoding='utf-8'):
        f = line.rstrip('\n').split('\t')
        if f[7] in ('PPLX', 'PPLH', 'PPLQ', 'PPLW', 'PPLCH'):
            continue
        rows[f[8]].append((norm(f[1]), int(f[14] or 0), f[1]))
    rank = {}
    for cc, xs in rows.items():
        xs.sort(key=lambda r: -r[1])
        d = {}
        for i, (n, _, _) in enumerate(xs):
            d.setdefault(n, (i + 1) / len(xs))
        rank[cc] = d
    out = {}
    for group, pairs in SETTLERS.items():
        per = {}
        for cc, srcs in pairs.items():
            xs = rows[cc]
            bands = collections.defaultdict(collections.Counter)
            copied = new = top = 0
            for i, (nm, _, _) in enumerate(xs):
                b = band(i + 1, len(xs))
                bands[b]['all'] += 1
                hit = next((s for s in srcs if nm in rank[s]), None)
                key = nm
                if not hit:
                    for pre in NEW_WORDS:
                        if nm.startswith(pre) and (hit := next((s for s in srcs if nm[len(pre):] in rank[s]), None)):
                            key = nm[len(pre):]
                            new += 1
                            break
                else:
                    copied += 1
                if hit:
                    bands[b]['hit'] += 1
                    top += rank[hit][key] <= 0.1
            n = copied + new
            per[cc] = {'towns': len(xs), 'share': round(n / len(xs), 3), 'newShare': round(new / max(1, n), 3), 'fromTop10': round(top / max(1, n), 3),
                       'bands': {b: round(c['hit'] / c['all'], 3) for b, c in bands.items()}}
        out[group] = {'countries': per, 'bands': {b: round(sum(v['bands'][b] for v in per.values()) / len(per), 3) for b in ('largest', 'large', 'middle', 'small')},
                      'newShare': round(sum(v['newShare'] for v in per.values()) / len(per), 3), 'fromTop10': round(sum(v['fromTop10'] for v in per.values()) / len(per), 3)}
    return out


def main(path):
    rows = collections.defaultdict(list)
    cc_to = {}
    for t, tr in TRADITIONS.items():
        for cc in tr['cc']:
            cc_to[cc] = t
    for line in open(path, encoding='utf-8'):
        f = line.rstrip('\n').split('\t')
        if f[7] in ('PPLX', 'PPLH', 'PPLQ', 'PPLW', 'PPLCH'):  # (quarters of towns, and lost or historical places)
            continue
        t = cc_to.get(f[8])
        if not t:
            continue
        tr = TRADITIONS[t]
        if tr.get('admin1') and f[10] not in tr['admin1']:
            continue
        rows[t].append((f[1], int(f[14] or 0), f[8]))
    out = {'source': 'GeoNames cities500 (places of 500 people or more), https://www.geonames.org, CC BY 4.0', 'traditions': {}}
    for t, tr in TRADITIONS.items():
        xs = sorted(rows[t], key=lambda r: -r[1])
        names = collections.Counter(norm(r[0]) for r in xs)
        res = {'towns': len(xs), 'shapes': {}, 'heads': {}, 'headForms': {}, 'mods': {}, 'pairs': {}, 'bands': {}, 'quals': {}}
        per_band = collections.defaultdict(collections.Counter)
        lens = collections.defaultdict(list)
        words2 = collections.Counter()
        linked = 0
        examples = collections.defaultdict(list)
        shape_examples = collections.defaultdict(list)
        for i, (name, pop, cc) in enumerate(xs):
            c = classify(name, tr)
            if not c:
                continue
            b = band(i + 1, len(xs))
            per_band[b][c['shape']] += 1
            lens[b].append(c['len'])
            words2[b] += c['words'] > 1
            linked += c['linked']
            res['shapes'][c['shape']] = res['shapes'].get(c['shape'], 0) + 1
            if c.get('head'):
                res['heads'][c['head']] = res['heads'].get(c['head'], 0) + 1
            if c.get('form'):
                res['headForms'][c['form']] = res['headForms'].get(c['form'], 0) + 1
            if c['shape'] == 'compound':
                m = c.get('mod') or 'name'
                res['mods'][m] = res['mods'].get(m, 0) + 1
                k = f"{m}+{c['head']}"
                res['pairs'][k] = res['pairs'].get(k, 0) + 1
                if len(examples[k]) < 4:
                    examples[k].append(name)
            if len(shape_examples[c['shape']]) < 6:
                shape_examples[c['shape']].append(name)
            if c['shape'] == 'again':
                res['quals'][c['qual']] = res['quals'].get(c['qual'], 0) + 1
        for b in ('largest', 'large', 'middle', 'small'):
            tot = sum(per_band[b].values()) or 1
            ls = sorted(lens[b]) or [0]
            res['bands'][b] = {'towns': tot, 'shapes': {k: round(v / tot, 3) for k, v in per_band[b].most_common()},
                               'medianLetters': ls[len(ls) // 2], 'twoWords': round(words2[b] / tot, 3)}
        total = len(xs) or 1
        hf = sorted(res['headForms'].values(), reverse=True)
        res['concentration'] = {'top1': round(sum(hf[:1]) / total, 3), 'top3': round(sum(hf[:3]) / total, 3), 'top10': round(sum(hf[:10]) / total, 3)}
        res['repeats'] = round(sum(v for v in names.values() if v > 1) / total, 3)
        ends = collections.Counter(nm.split()[-1][-3:] for nm in (norm(r[0]) for r in xs) if nm)
        te = [v for _, v in ends.most_common(10)]
        res['endings'] = {'top1': round(sum(te[:1]) / total, 3), 'top3': round(sum(te[:3]) / total, 3), 'top10': round(sum(te[:10]) / total, 3)}
        res['linked'] = round(linked / total, 3)
        res['examples'] = {k: v for k, v in examples.items() if res['pairs'][k] >= 3}
        res['shapeExamples'] = dict(shape_examples)
        res['adjective'], res['genitive'], res['build'] = TYPOLOGY[t]
        for k in ('shapes', 'heads', 'mods', 'quals'):
            res[k] = dict(sorted(res[k].items(), key=lambda kv: -kv[1]))
        res['headForms'] = dict(sorted(res['headForms'].items(), key=lambda kv: -kv[1])[:25])
        res['pairs'] = dict(sorted(res['pairs'].items(), key=lambda kv: -kv[1]))
        out['traditions'][t] = res
    # the world: every tradition counted alike, however many towns it has
    world = {'shapes': collections.Counter(), 'heads': collections.Counter(), 'mods': collections.Counter(), 'pairs': collections.Counter(),
             'quals': collections.Counter(), 'bands': {}}
    ts = out['traditions'].values()
    for res in ts:
        for k in ('shapes', 'heads', 'mods', 'pairs', 'quals'):
            tot = sum(res[k].values()) or 1
            for kk, v in res[k].items():
                world[k][kk] += v / tot / len(out['traditions'])
    for b in ('largest', 'large', 'middle', 'small'):
        sh = collections.Counter()
        for res in ts:
            for kk, v in res['bands'][b]['shapes'].items():
                sh[kk] += v / len(out['traditions'])
        world['bands'][b] = {'shapes': {k: round(v, 3) for k, v in sh.most_common()},
                             'medianLetters': sorted(r['bands'][b]['medianLetters'] for r in ts)[len(out['traditions']) // 2],
                             'twoWords': round(sum(r['bands'][b]['twoWords'] for r in ts) / len(out['traditions']), 3)}
    for k in ('shapes', 'heads', 'mods', 'pairs', 'quals'):
        world[k] = {kk: round(v, 4) for kk, v in world[k].most_common()}
    world['concentration'] = {k: round(sum(r['concentration'][k] for r in ts) / len(out['traditions']), 3) for k in ('top1', 'top3', 'top10')}
    world['repeats'] = round(sum(r['repeats'] for r in ts) / len(out['traditions']), 3)
    world['linked'] = round(sum(r['linked'] for r in ts) / len(out['traditions']), 3)
    out['world'] = world
    out['transfers'] = transfers(path)
    dest = ROOT / 'data' / 'real-toponymy.json'
    dest.write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding='utf-8')
    print(f'wrote {dest}')
    for g, v in out['transfers'].items():
        print(f"{g}: homeland names by size {v['bands']}, made new {round(100 * v['newShare'])}% of them, {round(100 * v['fromTop10'])}% from the homeland's biggest tenth")
    for t, res in out['traditions'].items():
        sh = res['shapes']
        tot = sum(sh.values()) or 1
        print(f"{t:14} {res['towns']:6}  " + '  '.join(f'{k} {round(100 * v / tot)}%' for k, v in sh.items())
              + f"  | top head {next(iter(res['headForms']), '-')} {round(100 * res['concentration']['top1'])}% top3 {round(100 * res['concentration']['top3'])}%"
              + f" | repeats {round(100 * res['repeats'])}%")


if __name__ == '__main__':
    main(sys.argv[1])
