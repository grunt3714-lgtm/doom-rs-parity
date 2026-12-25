//! The original's English texts (`d_englsh.h`, `dstrings.c`). A patch replaces
//! them by content: show them through `deh::Strings::get`.

pub const D_DEVSTR: &str = "Development mode ON.\n";
pub const D_CDROM: &str = "CD-ROM Version: default.cfg from c:\\doomdata\n";
pub const PRESSKEY: &str = "press a key.";
pub const PRESSYN: &str = "press y or n.";
pub const QUITMSG: &str = "are you sure you want to\nquit this great game?";
pub const LOADNET: &str = "you can't do load while in a net game!\n\npress a key.";
pub const QLOADNET: &str = "you can't quickload during a netgame!\n\npress a key.";
pub const QSAVESPOT: &str = "you haven't picked a quicksave slot yet!\n\npress a key.";
pub const SAVEDEAD: &str = "you can't save if you aren't playing!\n\npress a key.";
pub const QSPROMPT: &str = "\
quicksave over your game named\n\
\n\
'%s'?\n\
\n\
press y or n.";
pub const QLPROMPT: &str = "\
do you want to quickload the game named\n\
\n\
'%s'?\n\
\n\
press y or n.";
pub const NEWGAME: &str = "you can't start a new game\nwhile in a network game.\n\npress a key.";
pub const NIGHTMARE: &str =
    "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.";
pub const SWSTRING: &str = "\
this is the shareware version of doom.\n\
\n\
you need to order the entire trilogy.\n\
\n\
press a key.";
pub const MSGOFF: &str = "Messages OFF";
pub const MSGON: &str = "Messages ON";
pub const NETEND: &str = "you can't end a netgame!\n\npress a key.";
pub const ENDGAME: &str = "are you sure you want to end the game?\n\npress y or n.";
pub const DOSY: &str = "(press y to quit to dos.)";
pub const DETAILHI: &str = "High detail";
pub const DETAILLO: &str = "Low detail";
pub const GAMMALVL0: &str = "Gamma correction OFF";
pub const GAMMALVL1: &str = "Gamma correction level 1";
pub const GAMMALVL2: &str = "Gamma correction level 2";
pub const GAMMALVL3: &str = "Gamma correction level 3";
pub const GAMMALVL4: &str = "Gamma correction level 4";
pub const EMPTYSTRING: &str = "empty slot";
pub const GOTARMOR: &str = "Picked up the armor.";
pub const GOTMEGA: &str = "Picked up the MegaArmor!";
pub const GOTHTHBONUS: &str = "Picked up a health bonus.";
pub const GOTARMBONUS: &str = "Picked up an armor bonus.";
pub const GOTSTIM: &str = "Picked up a stimpack.";
pub const GOTMEDINEED: &str = "Picked up a medikit that you REALLY need!";
pub const GOTMEDIKIT: &str = "Picked up a medikit.";
pub const GOTSUPER: &str = "Supercharge!";
pub const GOTBLUECARD: &str = "Picked up a blue keycard.";
pub const GOTYELWCARD: &str = "Picked up a yellow keycard.";
pub const GOTREDCARD: &str = "Picked up a red keycard.";
pub const GOTBLUESKUL: &str = "Picked up a blue skull key.";
pub const GOTYELWSKUL: &str = "Picked up a yellow skull key.";
pub const GOTREDSKULL: &str = "Picked up a red skull key.";
pub const GOTINVUL: &str = "Invulnerability!";
pub const GOTBERSERK: &str = "Berserk!";
pub const GOTINVIS: &str = "Partial Invisibility";
pub const GOTSUIT: &str = "Radiation Shielding Suit";
pub const GOTMAP: &str = "Computer Area Map";
pub const GOTVISOR: &str = "Light Amplification Visor";
pub const GOTMSPHERE: &str = "MegaSphere!";
pub const GOTCLIP: &str = "Picked up a clip.";
pub const GOTCLIPBOX: &str = "Picked up a box of bullets.";
pub const GOTROCKET: &str = "Picked up a rocket.";
pub const GOTROCKBOX: &str = "Picked up a box of rockets.";
pub const GOTCELL: &str = "Picked up an energy cell.";
pub const GOTCELLBOX: &str = "Picked up an energy cell pack.";
pub const GOTSHELLS: &str = "Picked up 4 shotgun shells.";
pub const GOTSHELLBOX: &str = "Picked up a box of shotgun shells.";
pub const GOTBACKPACK: &str = "Picked up a backpack full of ammo!";
pub const GOTBFG9000: &str = "You got the BFG9000!  Oh, yes.";
pub const GOTCHAINGUN: &str = "You got the chaingun!";
pub const GOTCHAINSAW: &str = "A chainsaw!  Find some meat!";
pub const GOTLAUNCHER: &str = "You got the rocket launcher!";
pub const GOTPLASMA: &str = "You got the plasma gun!";
pub const GOTSHOTGUN: &str = "You got the shotgun!";
pub const GOTSHOTGUN2: &str = "You got the super shotgun!";
pub const PD_BLUEO: &str = "You need a blue key to activate this object";
pub const PD_REDO: &str = "You need a red key to activate this object";
pub const PD_YELLOWO: &str = "You need a yellow key to activate this object";
pub const PD_BLUEK: &str = "You need a blue key to open this door";
pub const PD_REDK: &str = "You need a red key to open this door";
pub const PD_YELLOWK: &str = "You need a yellow key to open this door";
pub const GGSAVED: &str = "game saved.";
pub const HUSTR_MSGU: &str = "[Message unsent]";
pub const HUSTR_E1M1: &str = "E1M1: Hangar";
pub const HUSTR_E1M2: &str = "E1M2: Nuclear Plant";
pub const HUSTR_E1M3: &str = "E1M3: Toxin Refinery";
pub const HUSTR_E1M4: &str = "E1M4: Command Control";
pub const HUSTR_E1M5: &str = "E1M5: Phobos Lab";
pub const HUSTR_E1M6: &str = "E1M6: Central Processing";
pub const HUSTR_E1M7: &str = "E1M7: Computer Station";
pub const HUSTR_E1M8: &str = "E1M8: Phobos Anomaly";
pub const HUSTR_E1M9: &str = "E1M9: Military Base";
pub const HUSTR_E2M1: &str = "E2M1: Deimos Anomaly";
pub const HUSTR_E2M2: &str = "E2M2: Containment Area";
pub const HUSTR_E2M3: &str = "E2M3: Refinery";
pub const HUSTR_E2M4: &str = "E2M4: Deimos Lab";
pub const HUSTR_E2M5: &str = "E2M5: Command Center";
pub const HUSTR_E2M6: &str = "E2M6: Halls of the Damned";
pub const HUSTR_E2M7: &str = "E2M7: Spawning Vats";
pub const HUSTR_E2M8: &str = "E2M8: Tower of Babel";
pub const HUSTR_E2M9: &str = "E2M9: Fortress of Mystery";
pub const HUSTR_E3M1: &str = "E3M1: Hell Keep";
pub const HUSTR_E3M2: &str = "E3M2: Slough of Despair";
pub const HUSTR_E3M3: &str = "E3M3: Pandemonium";
pub const HUSTR_E3M4: &str = "E3M4: House of Pain";
pub const HUSTR_E3M5: &str = "E3M5: Unholy Cathedral";
pub const HUSTR_E3M6: &str = "E3M6: Mt. Erebus";
pub const HUSTR_E3M7: &str = "E3M7: Limbo";
pub const HUSTR_E3M8: &str = "E3M8: Dis";
pub const HUSTR_E3M9: &str = "E3M9: Warrens";
pub const HUSTR_E4M1: &str = "E4M1: Hell Beneath";
pub const HUSTR_E4M2: &str = "E4M2: Perfect Hatred";
pub const HUSTR_E4M3: &str = "E4M3: Sever The Wicked";
pub const HUSTR_E4M4: &str = "E4M4: Unruly Evil";
pub const HUSTR_E4M5: &str = "E4M5: They Will Repent";
pub const HUSTR_E4M6: &str = "E4M6: Against Thee Wickedly";
pub const HUSTR_E4M7: &str = "E4M7: And Hell Followed";
pub const HUSTR_E4M8: &str = "E4M8: Unto The Cruel";
pub const HUSTR_E4M9: &str = "E4M9: Fear";
pub const HUSTR_1: &str = "level 1: entryway";
pub const HUSTR_2: &str = "level 2: underhalls";
pub const HUSTR_3: &str = "level 3: the gantlet";
pub const HUSTR_4: &str = "level 4: the focus";
pub const HUSTR_5: &str = "level 5: the waste tunnels";
pub const HUSTR_6: &str = "level 6: the crusher";
pub const HUSTR_7: &str = "level 7: dead simple";
pub const HUSTR_8: &str = "level 8: tricks and traps";
pub const HUSTR_9: &str = "level 9: the pit";
pub const HUSTR_10: &str = "level 10: refueling base";
pub const HUSTR_11: &str = "level 11: 'o' of destruction!";
pub const HUSTR_12: &str = "level 12: the factory";
pub const HUSTR_13: &str = "level 13: downtown";
pub const HUSTR_14: &str = "level 14: the inmost dens";
pub const HUSTR_15: &str = "level 15: industrial zone";
pub const HUSTR_16: &str = "level 16: suburbs";
pub const HUSTR_17: &str = "level 17: tenements";
pub const HUSTR_18: &str = "level 18: the courtyard";
pub const HUSTR_19: &str = "level 19: the citadel";
pub const HUSTR_20: &str = "level 20: gotcha!";
pub const HUSTR_21: &str = "level 21: nirvana";
pub const HUSTR_22: &str = "level 22: the catacombs";
pub const HUSTR_23: &str = "level 23: barrels o' fun";
pub const HUSTR_24: &str = "level 24: the chasm";
pub const HUSTR_25: &str = "level 25: bloodfalls";
pub const HUSTR_26: &str = "level 26: the abandoned mines";
pub const HUSTR_27: &str = "level 27: monster condo";
pub const HUSTR_28: &str = "level 28: the spirit world";
pub const HUSTR_29: &str = "level 29: the living end";
pub const HUSTR_30: &str = "level 30: icon of sin";
pub const HUSTR_31: &str = "level 31: wolfenstein";
pub const HUSTR_32: &str = "level 32: grosse";
pub const PHUSTR_1: &str = "level 1: congo";
pub const PHUSTR_2: &str = "level 2: well of souls";
pub const PHUSTR_3: &str = "level 3: aztec";
pub const PHUSTR_4: &str = "level 4: caged";
pub const PHUSTR_5: &str = "level 5: ghost town";
pub const PHUSTR_6: &str = "level 6: baron's lair";
pub const PHUSTR_7: &str = "level 7: caughtyard";
pub const PHUSTR_8: &str = "level 8: realm";
pub const PHUSTR_9: &str = "level 9: abattoire";
pub const PHUSTR_10: &str = "level 10: onslaught";
pub const PHUSTR_11: &str = "level 11: hunted";
pub const PHUSTR_12: &str = "level 12: speed";
pub const PHUSTR_13: &str = "level 13: the crypt";
pub const PHUSTR_14: &str = "level 14: genesis";
pub const PHUSTR_15: &str = "level 15: the twilight";
pub const PHUSTR_16: &str = "level 16: the omen";
pub const PHUSTR_17: &str = "level 17: compound";
pub const PHUSTR_18: &str = "level 18: neurosphere";
pub const PHUSTR_19: &str = "level 19: nme";
pub const PHUSTR_20: &str = "level 20: the death domain";
pub const PHUSTR_21: &str = "level 21: slayer";
pub const PHUSTR_22: &str = "level 22: impossible mission";
pub const PHUSTR_23: &str = "level 23: tombstone";
pub const PHUSTR_24: &str = "level 24: the final frontier";
pub const PHUSTR_25: &str = "level 25: the temple of darkness";
pub const PHUSTR_26: &str = "level 26: bunker";
pub const PHUSTR_27: &str = "level 27: anti-christ";
pub const PHUSTR_28: &str = "level 28: the sewers";
pub const PHUSTR_29: &str = "level 29: odyssey of noises";
pub const PHUSTR_30: &str = "level 30: the gateway of hell";
pub const PHUSTR_31: &str = "level 31: cyberden";
pub const PHUSTR_32: &str = "level 32: go 2 it";
pub const THUSTR_1: &str = "level 1: system control";
pub const THUSTR_2: &str = "level 2: human bbq";
pub const THUSTR_3: &str = "level 3: power control";
pub const THUSTR_4: &str = "level 4: wormhole";
pub const THUSTR_5: &str = "level 5: hanger";
pub const THUSTR_6: &str = "level 6: open season";
pub const THUSTR_7: &str = "level 7: prison";
pub const THUSTR_8: &str = "level 8: metal";
pub const THUSTR_9: &str = "level 9: stronghold";
pub const THUSTR_10: &str = "level 10: redemption";
pub const THUSTR_11: &str = "level 11: storage facility";
pub const THUSTR_12: &str = "level 12: crater";
pub const THUSTR_13: &str = "level 13: nukage processing";
pub const THUSTR_14: &str = "level 14: steel works";
pub const THUSTR_15: &str = "level 15: dead zone";
pub const THUSTR_16: &str = "level 16: deepest reaches";
pub const THUSTR_17: &str = "level 17: processing area";
pub const THUSTR_18: &str = "level 18: mill";
pub const THUSTR_19: &str = "level 19: shipping/respawning";
pub const THUSTR_20: &str = "level 20: central processing";
pub const THUSTR_21: &str = "level 21: administration center";
pub const THUSTR_22: &str = "level 22: habitat";
pub const THUSTR_23: &str = "level 23: lunar mining project";
pub const THUSTR_24: &str = "level 24: quarry";
pub const THUSTR_25: &str = "level 25: baron's den";
pub const THUSTR_26: &str = "level 26: ballistyx";
pub const THUSTR_27: &str = "level 27: mount pain";
pub const THUSTR_28: &str = "level 28: heck";
pub const THUSTR_29: &str = "level 29: river styx";
pub const THUSTR_30: &str = "level 30: last call";
pub const THUSTR_31: &str = "level 31: pharaoh";
pub const THUSTR_32: &str = "level 32: caribbean";
pub const HUSTR_CHATMACRO1: &str = "I'm ready to kick butt!";
pub const HUSTR_CHATMACRO2: &str = "I'm OK.";
pub const HUSTR_CHATMACRO3: &str = "I'm not looking too good!";
pub const HUSTR_CHATMACRO4: &str = "Help!";
pub const HUSTR_CHATMACRO5: &str = "You suck!";
pub const HUSTR_CHATMACRO6: &str = "Next time, scumbag...";
pub const HUSTR_CHATMACRO7: &str = "Come here!";
pub const HUSTR_CHATMACRO8: &str = "I'll take care of it.";
pub const HUSTR_CHATMACRO9: &str = "Yes";
pub const HUSTR_CHATMACRO0: &str = "No";
pub const HUSTR_TALKTOSELF1: &str = "You mumble to yourself";
pub const HUSTR_TALKTOSELF2: &str = "Who's there?";
pub const HUSTR_TALKTOSELF3: &str = "You scare yourself";
pub const HUSTR_TALKTOSELF4: &str = "You start to rave";
pub const HUSTR_TALKTOSELF5: &str = "You've lost it...";
pub const HUSTR_MESSAGESENT: &str = "[Message Sent]";
pub const HUSTR_PLRGREEN: &str = "Green: ";
pub const HUSTR_PLRINDIGO: &str = "Indigo: ";
pub const HUSTR_PLRBROWN: &str = "Brown: ";
pub const HUSTR_PLRRED: &str = "Red: ";
pub const AMSTR_FOLLOWON: &str = "Follow Mode ON";
pub const AMSTR_FOLLOWOFF: &str = "Follow Mode OFF";
pub const AMSTR_GRIDON: &str = "Grid ON";
pub const AMSTR_GRIDOFF: &str = "Grid OFF";
pub const AMSTR_MARKEDSPOT: &str = "Marked Spot";
pub const AMSTR_MARKSCLEARED: &str = "All Marks Cleared";
pub const STSTR_MUS: &str = "Music Change";
pub const STSTR_NOMUS: &str = "IMPOSSIBLE SELECTION";
pub const STSTR_DQDON: &str = "Degreelessness Mode On";
pub const STSTR_DQDOFF: &str = "Degreelessness Mode Off";
pub const STSTR_KFAADDED: &str = "Very Happy Ammo Added";
pub const STSTR_FAADDED: &str = "Ammo (no keys) Added";
pub const STSTR_NCON: &str = "No Clipping Mode ON";
pub const STSTR_NCOFF: &str = "No Clipping Mode OFF";
pub const STSTR_BEHOLD: &str = "inVuln, Str, Inviso, Rad, Allmap, or Lite-amp";
pub const STSTR_BEHOLDX: &str = "Power-up Toggled";
pub const STSTR_CHOPPERS: &str = "... doesn't suck - GM";
pub const STSTR_CLEV: &str = "Changing Level...";
pub const E1TEXT: &str = "\
Once you beat the big badasses and\n\
clean out the moon base you're supposed\n\
to win, aren't you? Aren't you? Where's\n\
your fat reward and ticket home? What\n\
the hell is this? It's not supposed to\n\
end this way!\n\
\n\
It stinks like rotten meat, but looks\n\
like the lost Deimos base.  Looks like\n\
you're stuck on The Shores of Hell.\n\
The only way out is through.\n\
\n\
To continue the DOOM experience, play\n\
The Shores of Hell and its amazing\n\
sequel, Inferno!\n";
pub const E2TEXT: &str = "\
You've done it! The hideous cyber-\n\
demon lord that ruled the lost Deimos\n\
moon base has been slain and you\n\
are triumphant! But ... where are\n\
you? You clamber to the edge of the\n\
moon and look down to see the awful\n\
truth.\n\
\n\
Deimos floats above Hell itself!\n\
You've never heard of anyone escaping\n\
from Hell, but you'll make the bastards\n\
sorry they ever heard of you! Quickly,\n\
you rappel down to  the surface of\n\
Hell.\n\
\n\
Now, it's on to the final chapter of\n\
DOOM! -- Inferno.";
pub const E3TEXT: &str = "\
The loathsome spiderdemon that\n\
masterminded the invasion of the moon\n\
bases and caused so much death has had\n\
its ass kicked for all time.\n\
\n\
A hidden doorway opens and you enter.\n\
You've proven too tough for Hell to\n\
contain, and now Hell at last plays\n\
fair -- for you emerge from the door\n\
to see the green fields of Earth!\n\
Home at last.\n\
\n\
You wonder what's been happening on\n\
Earth while you were battling evil\n\
unleashed. It's good that no Hell-\n\
spawn could have come through that\n\
door with you ...";
pub const E4TEXT: &str = "\
the spider mastermind must have sent forth\n\
its legions of hellspawn before your\n\
final confrontation with that terrible\n\
beast from hell.  but you stepped forward\n\
and brought forth eternal damnation and\n\
suffering upon the horde as a true hero\n\
would in the face of something so evil.\n\
\n\
besides, someone was gonna pay for what\n\
happened to daisy, your pet rabbit.\n\
\n\
but now, you see spread before you more\n\
potential pain and gibbitude as a nation\n\
of demons run amok among our cities.\n\
\n\
next stop, hell on earth!";
pub const C1TEXT: &str = "\
YOU HAVE ENTERED DEEPLY INTO THE INFESTED\n\
STARPORT. BUT SOMETHING IS WRONG. THE\n\
MONSTERS HAVE BROUGHT THEIR OWN REALITY\n\
WITH THEM, AND THE STARPORT'S TECHNOLOGY\n\
IS BEING SUBVERTED BY THEIR PRESENCE.\n\
\n\
AHEAD, YOU SEE AN OUTPOST OF HELL, A\n\
FORTIFIED ZONE. IF YOU CAN GET PAST IT,\n\
YOU CAN PENETRATE INTO THE HAUNTED HEART\n\
OF THE STARBASE AND FIND THE CONTROLLING\n\
SWITCH WHICH HOLDS EARTH'S POPULATION\n\
HOSTAGE.";
pub const C2TEXT: &str = "\
YOU HAVE WON! YOUR VICTORY HAS ENABLED\n\
HUMANKIND TO EVACUATE EARTH AND ESCAPE\n\
THE NIGHTMARE.  NOW YOU ARE THE ONLY\n\
HUMAN LEFT ON THE FACE OF THE PLANET.\n\
CANNIBAL MUTATIONS, CARNIVOROUS ALIENS,\n\
AND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.\n\
YOU SIT BACK AND WAIT FOR DEATH, CONTENT\n\
THAT YOU HAVE SAVED YOUR SPECIES.\n\
\n\
BUT THEN, EARTH CONTROL BEAMS DOWN A\n\
MESSAGE FROM SPACE: \"SENSORS HAVE LOCATED\n\
THE SOURCE OF THE ALIEN INVASION. IF YOU\n\
GO THERE, YOU MAY BE ABLE TO BLOCK THEIR\n\
ENTRY.  THE ALIEN BASE IS IN THE HEART OF\n\
YOUR OWN HOME CITY, NOT FAR FROM THE\n\
STARPORT.\" SLOWLY AND PAINFULLY YOU GET\n\
UP AND RETURN TO THE FRAY.";
pub const C3TEXT: &str = "\
YOU ARE AT THE CORRUPT HEART OF THE CITY,\n\
SURROUNDED BY THE CORPSES OF YOUR ENEMIES.\n\
YOU SEE NO WAY TO DESTROY THE CREATURES'\n\
ENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR\n\
TEETH AND PLUNGE THROUGH IT.\n\
\n\
THERE MUST BE A WAY TO CLOSE IT ON THE\n\
OTHER SIDE. WHAT DO YOU CARE IF YOU'VE\n\
GOT TO GO THROUGH HELL TO GET TO IT?";
pub const C4TEXT: &str = "\
THE HORRENDOUS VISAGE OF THE BIGGEST\n\
DEMON YOU'VE EVER SEEN CRUMBLES BEFORE\n\
YOU, AFTER YOU PUMP YOUR ROCKETS INTO\n\
HIS EXPOSED BRAIN. THE MONSTER SHRIVELS\n\
UP AND DIES, ITS THRASHING LIMBS\n\
DEVASTATING UNTOLD MILES OF HELL'S\n\
SURFACE.\n\
\n\
YOU'VE DONE IT. THE INVASION IS OVER.\n\
EARTH IS SAVED. HELL IS A WRECK. YOU\n\
WONDER WHERE BAD FOLKS WILL GO WHEN THEY\n\
DIE, NOW. WIPING THE SWEAT FROM YOUR\n\
FOREHEAD YOU BEGIN THE LONG TREK BACK\n\
HOME. REBUILDING EARTH OUGHT TO BE A\n\
LOT MORE FUN THAN RUINING IT WAS.\n";
pub const C5TEXT: &str = "\
CONGRATULATIONS, YOU'VE FOUND THE SECRET\n\
LEVEL! LOOKS LIKE IT'S BEEN BUILT BY\n\
HUMANS, RATHER THAN DEMONS. YOU WONDER\n\
WHO THE INMATES OF THIS CORNER OF HELL\n\
WILL BE.";
pub const C6TEXT: &str = "\
CONGRATULATIONS, YOU'VE FOUND THE\n\
SUPER SECRET LEVEL!  YOU'D BETTER\n\
BLAZE THROUGH THIS ONE!\n";
pub const P1TEXT: &str = "\
You gloat over the steaming carcass of the\n\
Guardian.  With its death, you've wrested\n\
the Accelerator from the stinking claws\n\
of Hell.  You relax and glance around the\n\
room.  Damn!  There was supposed to be at\n\
least one working prototype, but you can't\n\
see it. The demons must have taken it.\n\
\n\
You must find the prototype, or all your\n\
struggles will have been wasted. Keep\n\
moving, keep fighting, keep killing.\n\
Oh yes, keep living, too.";
pub const P2TEXT: &str = "\
Even the deadly Arch-Vile labyrinth could\n\
not stop you, and you've gotten to the\n\
prototype Accelerator which is soon\n\
efficiently and permanently deactivated.\n\
\n\
You're good at that kind of thing.";
pub const P3TEXT: &str = "\
You've bashed and battered your way into\n\
the heart of the devil-hive.  Time for a\n\
Search-and-Destroy mission, aimed at the\n\
Gatekeeper, whose foul offspring is\n\
cascading to Earth.  Yeah, he's bad. But\n\
you know who's worse!\n\
\n\
Grinning evilly, you check your gear, and\n\
get ready to give the bastard a little Hell\n\
of your own making!";
pub const P4TEXT: &str = "\
The Gatekeeper's evil face is splattered\n\
all over the place.  As its tattered corpse\n\
collapses, an inverted Gate forms and\n\
sucks down the shards of the last\n\
prototype Accelerator, not to mention the\n\
few remaining demons.  You're done. Hell\n\
has gone back to pounding bad dead folks \n\
instead of good live ones.  Remember to\n\
tell your grandkids to put a rocket\n\
launcher in your coffin. If you go to Hell\n\
when you die, you'll need it for some\n\
final cleaning-up ...";
pub const P5TEXT: &str = "\
You've found the second-hardest level we\n\
got. Hope you have a saved game a level or\n\
two previous.  If not, be prepared to die\n\
aplenty. For master marines only.";
pub const P6TEXT: &str = "\
Betcha wondered just what WAS the hardest\n\
level we had ready for ya?  Now you know.\n\
No one gets out alive.";
pub const T1TEXT: &str = "\
You've fought your way out of the infested\n\
experimental labs.   It seems that UAC has\n\
once again gulped it down.  With their\n\
high turnover, it must be hard for poor\n\
old UAC to buy corporate health insurance\n\
nowadays..\n\
\n\
Ahead lies the military complex, now\n\
swarming with diseased horrors hot to get\n\
their teeth into you. With luck, the\n\
complex still has some warlike ordnance\n\
laying around.";
pub const T2TEXT: &str = "\
You hear the grinding of heavy machinery\n\
ahead.  You sure hope they're not stamping\n\
out new hellspawn, but you're ready to\n\
ream out a whole herd if you have to.\n\
They might be planning a blood feast, but\n\
you feel about as mean as two thousand\n\
maniacs packed into one mad killer.\n\
\n\
You don't plan to go down easy.";
pub const T3TEXT: &str = "\
The vista opening ahead looks real damn\n\
familiar. Smells familiar, too -- like\n\
fried excrement. You didn't like this\n\
place before, and you sure as hell ain't\n\
planning to like it now. The more you\n\
brood on it, the madder you get.\n\
Hefting your gun, an evil grin trickles\n\
onto your face. Time to take some names.";
pub const T4TEXT: &str = "\
Suddenly, all is silent, from one horizon\n\
to the other. The agonizing echo of Hell\n\
fades away, the nightmare sky turns to\n\
blue, the heaps of monster corpses start \n\
to evaporate along with the evil stench \n\
that filled the air. Jeeze, maybe you've\n\
done it. Have you really won?\n\
\n\
Something rumbles in the distance.\n\
A blue light begins to glow inside the\n\
ruined skull of the demon-spitter.";
pub const T5TEXT: &str = "\
What now? Looks totally different. Kind\n\
of like King Tut's condo. Well,\n\
whatever's here can't be any worse\n\
than usual. Can it?  Or maybe it's best\n\
to let sleeping gods lie..";
pub const T6TEXT: &str = "\
Time for a vacation. You've burst the\n\
bowels of hell and by golly you're ready\n\
for a break. You mutter to yourself,\n\
Maybe someone else can kick Hell's ass\n\
next time around. Ahead lies a quiet town,\n\
with peaceful flowing water, quaint\n\
buildings, and presumably no Hellspawn.\n\
\n\
As you step off the transport, you hear\n\
the stomp of a cyberdemon's iron shoe.";
pub const CC_ZOMBIE: &str = "ZOMBIEMAN";
pub const CC_SHOTGUN: &str = "SHOTGUN GUY";
pub const CC_HEAVY: &str = "HEAVY WEAPON DUDE";
pub const CC_IMP: &str = "IMP";
pub const CC_DEMON: &str = "DEMON";
pub const CC_LOST: &str = "LOST SOUL";
pub const CC_CACO: &str = "CACODEMON";
pub const CC_HELL: &str = "HELL KNIGHT";
pub const CC_BARON: &str = "BARON OF HELL";
pub const CC_ARACH: &str = "ARACHNOTRON";
pub const CC_PAIN: &str = "PAIN ELEMENTAL";
pub const CC_REVEN: &str = "REVENANT";
pub const CC_MANCU: &str = "MANCUBUS";
pub const CC_ARCH: &str = "ARCH-VILE";
pub const CC_SPIDER: &str = "THE SPIDER MASTERMIND";
pub const CC_CYBER: &str = "THE CYBERDEMON";
pub const CC_HERO: &str = "OUR HERO";
pub const SAVEGAMENAME: &str = "doomsav";

/// The questions when you quit DOOM.
pub const DOOM1_ENDMSG: [&str; 8] = [
    "are you sure you want to\nquit this great game?",
    "please don't leave, there's more\ndemons to toast!",
    "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.",
    "you're trying to say you like dos\nbetter than me, right?",
    "don't leave yet -- there's a\ndemon around that corner!",
    "ya know, next time you come in here\ni'm gonna toast ya.",
    "go ahead and leave. see if i care.",
];

/// The questions when you quit DOOM II.
pub const DOOM2_ENDMSG: [&str; 8] = [
    "are you sure you want to\nquit this great game?",
    "you want to quit?\nthen, thou hast lost an eighth!",
    "don't go now, there's a \ndimensional shambler waiting\nat the dos prompt!",
    "get outta here and go back\nto your boring programs.",
    "if i were your boss, i'd \n deathmatch ya in a minute!",
    "look, bud. you leave now\nand you forfeit your body count!",
    "just leave. when you come\nback, i'll be waiting with a bat.",
    "you're lucky i don't smack\nyou for thinking about leaving.",
];

/// The names by which a `[STRINGS]` section calls the texts (`deh_bexstr.c`).
pub const BEX_STRINGS: [(&str, &str); 290] = [
    ("D_DEVSTR", D_DEVSTR),
    ("D_CDROM", D_CDROM),
    ("QUITMSG", QUITMSG),
    ("LOADNET", LOADNET),
    ("QLOADNET", QLOADNET),
    ("QSAVESPOT", QSAVESPOT),
    ("SAVEDEAD", SAVEDEAD),
    ("QSPROMPT", QSPROMPT),
    ("QLPROMPT", QLPROMPT),
    ("NEWGAME", NEWGAME),
    ("NIGHTMARE", NIGHTMARE),
    ("SWSTRING", SWSTRING),
    ("MSGOFF", MSGOFF),
    ("MSGON", MSGON),
    ("NETEND", NETEND),
    ("ENDGAME", ENDGAME),
    ("DETAILHI", DETAILHI),
    ("DETAILLO", DETAILLO),
    ("GAMMALVL0", GAMMALVL0),
    ("GAMMALVL1", GAMMALVL1),
    ("GAMMALVL2", GAMMALVL2),
    ("GAMMALVL3", GAMMALVL3),
    ("GAMMALVL4", GAMMALVL4),
    ("EMPTYSTRING", EMPTYSTRING),
    ("GGSAVED", GGSAVED),
    ("SAVEGAMENAME", SAVEGAMENAME),
    ("GOTARMOR", GOTARMOR),
    ("GOTMEGA", GOTMEGA),
    ("GOTHTHBONUS", GOTHTHBONUS),
    ("GOTARMBONUS", GOTARMBONUS),
    ("GOTSTIM", GOTSTIM),
    ("GOTMEDINEED", GOTMEDINEED),
    ("GOTMEDIKIT", GOTMEDIKIT),
    ("GOTSUPER", GOTSUPER),
    ("GOTBLUECARD", GOTBLUECARD),
    ("GOTYELWCARD", GOTYELWCARD),
    ("GOTREDCARD", GOTREDCARD),
    ("GOTBLUESKUL", GOTBLUESKUL),
    ("GOTYELWSKUL", GOTYELWSKUL),
    ("GOTREDSKULL", GOTREDSKULL),
    ("GOTINVUL", GOTINVUL),
    ("GOTBERSERK", GOTBERSERK),
    ("GOTINVIS", GOTINVIS),
    ("GOTSUIT", GOTSUIT),
    ("GOTMAP", GOTMAP),
    ("GOTVISOR", GOTVISOR),
    ("GOTMSPHERE", GOTMSPHERE),
    ("GOTCLIP", GOTCLIP),
    ("GOTCLIPBOX", GOTCLIPBOX),
    ("GOTROCKET", GOTROCKET),
    ("GOTROCKBOX", GOTROCKBOX),
    ("GOTCELL", GOTCELL),
    ("GOTCELLBOX", GOTCELLBOX),
    ("GOTSHELLS", GOTSHELLS),
    ("GOTSHELLBOX", GOTSHELLBOX),
    ("GOTBACKPACK", GOTBACKPACK),
    ("GOTBFG9000", GOTBFG9000),
    ("GOTCHAINGUN", GOTCHAINGUN),
    ("GOTCHAINSAW", GOTCHAINSAW),
    ("GOTLAUNCHER", GOTLAUNCHER),
    ("GOTPLASMA", GOTPLASMA),
    ("GOTSHOTGUN", GOTSHOTGUN),
    ("GOTSHOTGUN2", GOTSHOTGUN2),
    ("PD_BLUEO", PD_BLUEO),
    ("PD_REDO", PD_REDO),
    ("PD_YELLOWO", PD_YELLOWO),
    ("PD_BLUEK", PD_BLUEK),
    ("PD_REDK", PD_REDK),
    ("PD_YELLOWK", PD_YELLOWK),
    ("HUSTR_MSGU", HUSTR_MSGU),
    ("HUSTR_MESSAGESENT", HUSTR_MESSAGESENT),
    ("HUSTR_CHATMACRO0", HUSTR_CHATMACRO0),
    ("HUSTR_CHATMACRO1", HUSTR_CHATMACRO1),
    ("HUSTR_CHATMACRO2", HUSTR_CHATMACRO2),
    ("HUSTR_CHATMACRO3", HUSTR_CHATMACRO3),
    ("HUSTR_CHATMACRO4", HUSTR_CHATMACRO4),
    ("HUSTR_CHATMACRO5", HUSTR_CHATMACRO5),
    ("HUSTR_CHATMACRO6", HUSTR_CHATMACRO6),
    ("HUSTR_CHATMACRO7", HUSTR_CHATMACRO7),
    ("HUSTR_CHATMACRO8", HUSTR_CHATMACRO8),
    ("HUSTR_CHATMACRO9", HUSTR_CHATMACRO9),
    ("HUSTR_TALKTOSELF1", HUSTR_TALKTOSELF1),
    ("HUSTR_TALKTOSELF2", HUSTR_TALKTOSELF2),
    ("HUSTR_TALKTOSELF3", HUSTR_TALKTOSELF3),
    ("HUSTR_TALKTOSELF4", HUSTR_TALKTOSELF4),
    ("HUSTR_TALKTOSELF5", HUSTR_TALKTOSELF5),
    ("HUSTR_PLRGREEN", HUSTR_PLRGREEN),
    ("HUSTR_PLRINDIGO", HUSTR_PLRINDIGO),
    ("HUSTR_PLRBROWN", HUSTR_PLRBROWN),
    ("HUSTR_PLRRED", HUSTR_PLRRED),
    ("HUSTR_E1M1", HUSTR_E1M1),
    ("HUSTR_E1M2", HUSTR_E1M2),
    ("HUSTR_E1M3", HUSTR_E1M3),
    ("HUSTR_E1M4", HUSTR_E1M4),
    ("HUSTR_E1M5", HUSTR_E1M5),
    ("HUSTR_E1M6", HUSTR_E1M6),
    ("HUSTR_E1M7", HUSTR_E1M7),
    ("HUSTR_E1M8", HUSTR_E1M8),
    ("HUSTR_E1M9", HUSTR_E1M9),
    ("HUSTR_E2M1", HUSTR_E2M1),
    ("HUSTR_E2M2", HUSTR_E2M2),
    ("HUSTR_E2M3", HUSTR_E2M3),
    ("HUSTR_E2M4", HUSTR_E2M4),
    ("HUSTR_E2M5", HUSTR_E2M5),
    ("HUSTR_E2M6", HUSTR_E2M6),
    ("HUSTR_E2M7", HUSTR_E2M7),
    ("HUSTR_E2M8", HUSTR_E2M8),
    ("HUSTR_E2M9", HUSTR_E2M9),
    ("HUSTR_E3M1", HUSTR_E3M1),
    ("HUSTR_E3M2", HUSTR_E3M2),
    ("HUSTR_E3M3", HUSTR_E3M3),
    ("HUSTR_E3M4", HUSTR_E3M4),
    ("HUSTR_E3M5", HUSTR_E3M5),
    ("HUSTR_E3M6", HUSTR_E3M6),
    ("HUSTR_E3M7", HUSTR_E3M7),
    ("HUSTR_E3M8", HUSTR_E3M8),
    ("HUSTR_E3M9", HUSTR_E3M9),
    ("HUSTR_E4M1", HUSTR_E4M1),
    ("HUSTR_E4M2", HUSTR_E4M2),
    ("HUSTR_E4M3", HUSTR_E4M3),
    ("HUSTR_E4M4", HUSTR_E4M4),
    ("HUSTR_E4M5", HUSTR_E4M5),
    ("HUSTR_E4M6", HUSTR_E4M6),
    ("HUSTR_E4M7", HUSTR_E4M7),
    ("HUSTR_E4M8", HUSTR_E4M8),
    ("HUSTR_E4M9", HUSTR_E4M9),
    ("HUSTR_1", HUSTR_1),
    ("HUSTR_2", HUSTR_2),
    ("HUSTR_3", HUSTR_3),
    ("HUSTR_4", HUSTR_4),
    ("HUSTR_5", HUSTR_5),
    ("HUSTR_6", HUSTR_6),
    ("HUSTR_7", HUSTR_7),
    ("HUSTR_8", HUSTR_8),
    ("HUSTR_9", HUSTR_9),
    ("HUSTR_10", HUSTR_10),
    ("HUSTR_11", HUSTR_11),
    ("HUSTR_12", HUSTR_12),
    ("HUSTR_13", HUSTR_13),
    ("HUSTR_14", HUSTR_14),
    ("HUSTR_15", HUSTR_15),
    ("HUSTR_16", HUSTR_16),
    ("HUSTR_17", HUSTR_17),
    ("HUSTR_18", HUSTR_18),
    ("HUSTR_19", HUSTR_19),
    ("HUSTR_20", HUSTR_20),
    ("HUSTR_21", HUSTR_21),
    ("HUSTR_22", HUSTR_22),
    ("HUSTR_23", HUSTR_23),
    ("HUSTR_24", HUSTR_24),
    ("HUSTR_25", HUSTR_25),
    ("HUSTR_26", HUSTR_26),
    ("HUSTR_27", HUSTR_27),
    ("HUSTR_28", HUSTR_28),
    ("HUSTR_29", HUSTR_29),
    ("HUSTR_30", HUSTR_30),
    ("HUSTR_31", HUSTR_31),
    ("HUSTR_32", HUSTR_32),
    ("PHUSTR_1", PHUSTR_1),
    ("PHUSTR_2", PHUSTR_2),
    ("PHUSTR_3", PHUSTR_3),
    ("PHUSTR_4", PHUSTR_4),
    ("PHUSTR_5", PHUSTR_5),
    ("PHUSTR_6", PHUSTR_6),
    ("PHUSTR_7", PHUSTR_7),
    ("PHUSTR_8", PHUSTR_8),
    ("PHUSTR_9", PHUSTR_9),
    ("PHUSTR_10", PHUSTR_10),
    ("PHUSTR_11", PHUSTR_11),
    ("PHUSTR_12", PHUSTR_12),
    ("PHUSTR_13", PHUSTR_13),
    ("PHUSTR_14", PHUSTR_14),
    ("PHUSTR_15", PHUSTR_15),
    ("PHUSTR_16", PHUSTR_16),
    ("PHUSTR_17", PHUSTR_17),
    ("PHUSTR_18", PHUSTR_18),
    ("PHUSTR_19", PHUSTR_19),
    ("PHUSTR_20", PHUSTR_20),
    ("PHUSTR_21", PHUSTR_21),
    ("PHUSTR_22", PHUSTR_22),
    ("PHUSTR_23", PHUSTR_23),
    ("PHUSTR_24", PHUSTR_24),
    ("PHUSTR_25", PHUSTR_25),
    ("PHUSTR_26", PHUSTR_26),
    ("PHUSTR_27", PHUSTR_27),
    ("PHUSTR_28", PHUSTR_28),
    ("PHUSTR_29", PHUSTR_29),
    ("PHUSTR_30", PHUSTR_30),
    ("PHUSTR_31", PHUSTR_31),
    ("PHUSTR_32", PHUSTR_32),
    ("THUSTR_1", THUSTR_1),
    ("THUSTR_2", THUSTR_2),
    ("THUSTR_3", THUSTR_3),
    ("THUSTR_4", THUSTR_4),
    ("THUSTR_5", THUSTR_5),
    ("THUSTR_6", THUSTR_6),
    ("THUSTR_7", THUSTR_7),
    ("THUSTR_8", THUSTR_8),
    ("THUSTR_9", THUSTR_9),
    ("THUSTR_10", THUSTR_10),
    ("THUSTR_11", THUSTR_11),
    ("THUSTR_12", THUSTR_12),
    ("THUSTR_13", THUSTR_13),
    ("THUSTR_14", THUSTR_14),
    ("THUSTR_15", THUSTR_15),
    ("THUSTR_16", THUSTR_16),
    ("THUSTR_17", THUSTR_17),
    ("THUSTR_18", THUSTR_18),
    ("THUSTR_19", THUSTR_19),
    ("THUSTR_20", THUSTR_20),
    ("THUSTR_21", THUSTR_21),
    ("THUSTR_22", THUSTR_22),
    ("THUSTR_23", THUSTR_23),
    ("THUSTR_24", THUSTR_24),
    ("THUSTR_25", THUSTR_25),
    ("THUSTR_26", THUSTR_26),
    ("THUSTR_27", THUSTR_27),
    ("THUSTR_28", THUSTR_28),
    ("THUSTR_29", THUSTR_29),
    ("THUSTR_30", THUSTR_30),
    ("THUSTR_31", THUSTR_31),
    ("THUSTR_32", THUSTR_32),
    ("AMSTR_FOLLOWON", AMSTR_FOLLOWON),
    ("AMSTR_FOLLOWOFF", AMSTR_FOLLOWOFF),
    ("AMSTR_GRIDON", AMSTR_GRIDON),
    ("AMSTR_GRIDOFF", AMSTR_GRIDOFF),
    ("AMSTR_MARKEDSPOT", AMSTR_MARKEDSPOT),
    ("AMSTR_MARKSCLEARED", AMSTR_MARKSCLEARED),
    ("STSTR_MUS", STSTR_MUS),
    ("STSTR_NOMUS", STSTR_NOMUS),
    ("STSTR_DQDON", STSTR_DQDON),
    ("STSTR_DQDOFF", STSTR_DQDOFF),
    ("STSTR_KFAADDED", STSTR_KFAADDED),
    ("STSTR_FAADDED", STSTR_FAADDED),
    ("STSTR_NCON", STSTR_NCON),
    ("STSTR_NCOFF", STSTR_NCOFF),
    ("STSTR_BEHOLD", STSTR_BEHOLD),
    ("STSTR_BEHOLDX", STSTR_BEHOLDX),
    ("STSTR_CHOPPERS", STSTR_CHOPPERS),
    ("STSTR_CLEV", STSTR_CLEV),
    ("E1TEXT", E1TEXT),
    ("E2TEXT", E2TEXT),
    ("E3TEXT", E3TEXT),
    ("E4TEXT", E4TEXT),
    ("C1TEXT", C1TEXT),
    ("C2TEXT", C2TEXT),
    ("C3TEXT", C3TEXT),
    ("C4TEXT", C4TEXT),
    ("C5TEXT", C5TEXT),
    ("C6TEXT", C6TEXT),
    ("P1TEXT", P1TEXT),
    ("P2TEXT", P2TEXT),
    ("P3TEXT", P3TEXT),
    ("P4TEXT", P4TEXT),
    ("P5TEXT", P5TEXT),
    ("P6TEXT", P6TEXT),
    ("T1TEXT", T1TEXT),
    ("T2TEXT", T2TEXT),
    ("T3TEXT", T3TEXT),
    ("T4TEXT", T4TEXT),
    ("T5TEXT", T5TEXT),
    ("T6TEXT", T6TEXT),
    ("CC_ZOMBIE", CC_ZOMBIE),
    ("CC_SHOTGUN", CC_SHOTGUN),
    ("CC_HEAVY", CC_HEAVY),
    ("CC_IMP", CC_IMP),
    ("CC_DEMON", CC_DEMON),
    ("CC_LOST", CC_LOST),
    ("CC_CACO", CC_CACO),
    ("CC_HELL", CC_HELL),
    ("CC_BARON", CC_BARON),
    ("CC_ARACH", CC_ARACH),
    ("CC_PAIN", CC_PAIN),
    ("CC_REVEN", CC_REVEN),
    ("CC_MANCU", CC_MANCU),
    ("CC_ARCH", CC_ARCH),
    ("CC_SPIDER", CC_SPIDER),
    ("CC_CYBER", CC_CYBER),
    ("CC_HERO", CC_HERO),
    ("BGFLATE1", "FLOOR4_8"),
    ("BGFLATE2", "SFLR6_1"),
    ("BGFLATE3", "MFLR8_4"),
    ("BGFLATE4", "MFLR8_3"),
    ("BGFLAT06", "SLIME16"),
    ("BGFLAT11", "RROCK14"),
    ("BGFLAT20", "RROCK07"),
    ("BGFLAT30", "RROCK17"),
    ("BGFLAT15", "RROCK13"),
    ("BGFLAT31", "RROCK19"),
    ("BGCASTCALL", "BOSSBACK"),
];
