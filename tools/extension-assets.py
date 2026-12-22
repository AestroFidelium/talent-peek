#!/usr/bin/env python3
"""Copy the game's art for the extension's overlay and write its hero catalog.

The overlay copies the game's own leader panel (HeroLeaderPanel.StormLayout) and talent
panel (HeroTalentTreeSelectionPanel.StormLayout), so their textures and font come from the
game, extracted from CASC into one folder
(--extracted, default /mnt/Projects/HotsExtracted). Nothing here runs at build time:
the copied files, extension/catalog.js, extension/talents.js, extension/abilities.js and
extension/vehicles.js are committed, and this script is rerun when the game or the hero list
changes. The texts of the talents and abilities are computed by the hots-data crate (`cargo
run -p hots-data`), so this runs in the dev shell. extension/status.js is written by hand;
this checks the talents and abilities it names.

    tools/extension-assets.py [--extracted DIR] [HERO ...]

HERO is a hero's internal id as the snapshot's `h` carries it (Muradin, Crusader,
LiLi). Without any, every hero with a talent tree is taken.
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
OUT = REPO / "extension"

TEXTURES = "heroes.stormmod/base.stormassets/Assets/Textures"
# The header font and the standard one (the tooltips' text).
FONTS = [
    "mods/core.stormmod/base.stormdata/UI/Fonts/MetronicforBlizzard-Bold.otf",
    "mods/core.stormmod/base.stormdata/UI/Fonts/MetronicforBlizzard.otf",
]
GAME_DATA = [
    "heroesdata.stormmod/base.stormdata/GameData/**/*.xml",
    "heromods/*/base.stormdata/GameData/**/*.xml",
]
STRINGS = [
    "heroesdata.stormmod/enus.stormdata/LocalizedData/GameStrings.txt",
    "heromods/*/enus.stormdata/LocalizedData/GameStrings.txt",
]

# The panel's own art, by the file names the game's Assets.txt gives it.
UI = """
storm_ui_ingame_leader_background storm_ui_ingame_leader_background_mask
storm_ui_ingame_leader_backgroundhex storm_ui_ingame_leader_background_verticalborder
storm_ui_ingame_leader_background_horizontalborder
storm_ui_ingame_leader_background_horizontalborder_bottom
storm_ui_ingame_leader_background_bottomborder storm_ui_ingame_leader_background_teamside
storm_heroselect_customize_closebutton_normal storm_heroselect_customize_closebutton_hover
storm_heroselect_customize_closebutton_down
storm_ui_vc_widget_button_base storm_ui_vc_voice_player_exited
storm_ui_ingame_leader_filter_off storm_ui_ingame_leader_filter_on
storm_ui_scorescreen_playerbg storm_ui_scorescreen_playerbg_gold
storm_ui_scorescreen_playerbg_horizontalline storm_ui_ingame_leader_scoreinset_portraitfade
storm_ui_ingame_leader_talent_bg storm_ui_ingame_leader_talent_unavailable
storm_ui_ingame_leader_talent_unselected storm_ui_ingame_leader_talent_available
storm_ui_ingame_leader_talent_available_ult storm_ui_ingame_leader_ultimate_unavailable
storm_ui_ingame_leader_progressbar storm_ui_ingame_leader_progressbar_red
storm_ui_ingame_tab_screen_quest_progress_bar storm_ui_ingame_tab_screen_questcomplete
storm_ui_hud_log_icon_quest storm_ui_glues_ranked_portrait_backgroundtiles_glow
storm_ui_scorescreen_icon_kills_blue storm_ui_scorescreen_icon_kills_red
storm_ui_tooltip_topborder
storm_ui_ingame_talentpanel_upgrade_quest_icon
""".split()
# The talent panel (HeroTalentTreeSelectionPanel) and its rows' hotkey frames.
UI += """
storm_ui_ingame_talentpanelbase
storm_ui_ingame_talentpanel_talentavailable storm_ui_ingame_talentpanel_talentdown
storm_ui_ingame_talentpanel_talentselected storm_ui_ingame_talentpanel_talentunavailable
storm_ui_talentborder storm_ui_talentborder_unavailable hud_btn_bg_ability_alphamask
storm_ui_ingame_shop_shopbuttonnormal storm_ui_ingame_shop_shopbuttonselected
storm_ui_ingame_shop_shopbuttonhover storm_ui_ingame_shop_shopbuttonavailable
storm_ui_ingame_talentpanel_questiconborder
storm_ui_heroselect_customizepanel_hotkeyborder_ability
storm_ui_heroselect_customizepanel_hotkeyborder_heroic
storm_ui_heroselect_customizepanel_hotkeyborder_passive
storm_ui_heroselect_customizepanel_hotkeyborder_active
storm_ui_heroselect_customizepanel_abilityframe_upgradearrow
""".split()
# The command card drawn for another hero's abilities.
UI += """
storm_ui_ingame_abilitybuttonborder hud_btn_bg_ability_passive hud_btn_bg_ability_locked
hud_btn_bg_ability_inventory_alphamask
hud_btn_bg_ability_bookend_l_normal hud_btn_bg_ability_bookend_l_alphamask
storm_ui_icon_generic_mount
""".split()
# Another hero's widget: the ring, its icon's mask and Hanzo's arrow.
UI += """
storm_ui_hud_chrome_ring storm_ui_hud_genericheroui_ringicon_mask storm_ui_hud_hanzo_arrow_basic
""".split()
UI += [
    f"storm_ui_deathrecap_{tab}_button{state}"
    for tab in ["stats", "talents", "death_recap"]
    for state in ["", "_over", "_down", "_selected", "_disabled"]
]
UI += [
    f"storm_ui_scorescreen_icon_{icon}{state}"
    for icon in [
        "kill", "assist", "death", "siegedamage", "herodamage", "healedandabsorbed",
        "selfhealingshielding", "xpcontribution",
    ]
    for state in ["", "_hover", "_active"]
]

# The game's tooltips of the panel's buttons: the sort buttons' score values and the tabs.
TIPS = {
    "kills": "ScoreValue/Tooltip/SoloKill",
    "assists": "ScoreValue/Tooltip/Assists",
    "deaths": "ScoreValue/Tooltip/Deaths",
    "siegeDamage": "ScoreValue/Tooltip/SiegeDamage",
    "heroDamage": "ScoreValue/Tooltip/HeroDamage",
    "healing": "ScoreValue/Tooltip/Healing",
    "selfHealing": "ScoreValue/Tooltip/SelfHealing",
    "experience": "ScoreValue/Tooltip/ExperienceContribution",
    "showStats": "UI/HeroLeaderPanel/ToggleDisplayButton/ShowStats",
    "showTalents": "UI/HeroLeaderPanel/ToggleDisplayButton/ShowTalents",
    "showDeathRecap": "UI/HeroLeaderPanel/ToggleDisplayButton/ShowDeathRecap",
}

# The child element of each catalog entry this script reads.
FIELDS = {"CHero": "ScoreScreenImage", "CTalent": "Face", "CButton": "Icon"}


class Game:
    """What the extracted game says about heroes, talents and their art."""

    def __init__(self, root):
        self.root = root
        # Assets.txt and the extracted files disagree on case.
        self.textures = {p.name.lower(): p for p in (root / TEXTURES).iterdir()}
        self.values = {tag: {} for tag in FIELDS}
        self.trees = {}
        self.names = {}
        self.tips = {}
        for pattern in GAME_DATA:
            for path in root.glob(pattern):
                self._read_catalog(path)
        for pattern in STRINGS:
            for path in root.glob(pattern):
                self._read_strings(path)

    def _read_catalog(self, path):
        try:
            catalog = ET.parse(path).getroot()
        except ET.ParseError:
            return
        for entry in catalog:
            ident, field = entry.get("id"), FIELDS.get(entry.tag)
            if ident is None or field is None:
                continue
            found = entry.find(field)
            if found is not None and found.get("value"):
                self.values[entry.tag][ident] = found.get("value")
            if entry.tag == "CHero":
                talents = [t.get("Talent") for t in entry.findall("TalentTreeArray")]
                if any(talents):
                    self.trees[ident] = [t for t in talents if t]

    def _read_strings(self, path):
        for line in path.read_text(encoding="utf-8-sig").splitlines():
            key, _, value = line.partition("=")
            if key.startswith("Hero/Name/"):
                self.names[key.removeprefix("Hero/Name/")] = value
            elif key in TIP_KEYS:
                self.tips[key] = value

    def texture(self, name):
        path = self.textures.get(name.lower())
        if path is None:
            sys.exit(f"missing texture {name}")
        return path

    def portrait(self, hero):
        image = self.values["CHero"].get(hero)
        if image is None:
            # Newer heroes leave the field to the naming convention.
            return f"storm_ui_ingame_hero_leaderboard_{hero.lower()}.png"
        return png_name(image)

    def talent_icon(self, talent):
        icon = self.values["CButton"].get(self.values["CTalent"].get(talent, ""))
        return None if icon is None else png_name(icon)


TIP_KEYS = set(TIPS.values())


def plain(key, text):
    """A button tooltip's text: its line breaks; it has no other markup."""
    text = text.replace("<n/>", "\n")
    if "<" in text:
        sys.exit(f"markup this script does not read in {key}: {text}")
    return text


def png_name(value):
    """`Assets\\Textures\\Foo.dds` -> `foo.png`, the extraction's name for it."""
    return re.split(r"[\\/]", value)[-1].lower().removesuffix(".dds") + ".png"


def copy(src, dst):
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--extracted", type=Path, default=Path("/mnt/Projects/HotsExtracted"))
    parser.add_argument("heroes", nargs="*")
    args = parser.parse_args()
    game = Game(args.extracted)

    for name in UI:
        copy(game.texture(name + ".png"), OUT / "img/ui" / (name + ".png"))
    for font in FONTS:
        copy(args.extracted / font, OUT / "fonts" / Path(font).name)

    heroes = args.heroes or sorted(game.trees)
    missing = [key for key in TIP_KEYS if key not in game.tips]
    if missing:
        sys.exit(f"missing strings {missing}")
    catalog = {
        "heroes": {},
        "talents": {},
        "tips": {name: plain(key, game.tips[key]) for name, key in TIPS.items()},
    }
    for hero in heroes:
        if hero not in game.trees:
            sys.exit(f"unknown hero {hero}")
        portrait = game.portrait(hero)
        copy(game.texture(portrait), OUT / "img/heroes" / portrait)
        catalog["heroes"][hero] = {
            "name": game.names.get(hero, hero),
            "portrait": "img/heroes/" + portrait,
        }
        for talent in game.trees[hero]:
            icon = game.talent_icon(talent)
            if icon is not None:
                copy(game.texture(icon), OUT / "img/talents" / icon)
                catalog["talents"][talent] = "img/talents/" + icon

    talents = hero_texts("talents", args.extracted, heroes)
    abilities = hero_texts("abilities", args.extracted, heroes)
    vehicles = hero_texts("vehicles", args.extracted, [])
    listed, quests = constants(abilities)
    driven, = constants(vehicles)
    if not args.heroes:
        check_status(constants(talents)[0], listed)

    # The modules name the icons of the abilities and the quests by their textures; the page
    # takes their paths from the catalog. Most are a talent's icon too, and there already.
    shared = set(catalog["talents"].values())

    def icon(entry):
        if "icon" not in entry:
            return None
        name = entry["icon"] + ".png"
        path = f"img/talents/{name}"
        if path not in shared:
            path = f"img/abilities/{name}"
            copy(game.texture(name), OUT / path)
        return path

    catalog["abilities"] = {
        ability["id"]: path
        for of in (listed, driven) for each in of.values() for ability in each
        if (path := icon(ability)) is not None
    }
    catalog["quests"] = {hero: [icon(quest) for quest in each] for hero, each in quests.items()}

    body = json.dumps(catalog, indent=2, sort_keys=True)
    (OUT / "catalog.js").write_text(
        "// Generated by tools/extension-assets.py from the game's data: do not edit.\n"
        f"export const CATALOG = {body};\n",
        encoding="utf-8",
    )
    for name, module in (("talents", talents), ("abilities", abilities), ("vehicles", vehicles)):
        (OUT / f"{name}.js").write_text(module, encoding="utf-8")
    print(f"{len(UI)} UI textures, {len(catalog['heroes'])} heroes, "
          f"{len(catalog['talents'])} talents, "
          f"{sum(len(each) for each in listed.values())} abilities, "
          f"{sum(len(each) for each in quests.values())} quests")


def constants(module):
    """The values of a generated module's constants, in order."""
    return [json.loads(value) for value in
            re.findall(r"^export const \w+ = (.*?);$", module, re.MULTILINE | re.DOTALL)]


def check_status(talents, abilities):
    """Stops at a hero, a talent or an ability of extension/status.js the game does not have."""
    known = {"quest", "attack"} | talents.keys()
    known |= {ability["id"] for each in abilities.values() for ability in each}
    table = (OUT / "status.js").read_text(encoding="utf-8")
    for hero, ids in re.findall(r"^  (\w+): \[(.*?)\]", table, re.MULTILINE | re.DOTALL):
        unknown = set(re.findall(r'"(\w+)"', ids)) - known
        if hero not in abilities or unknown:
            sys.exit(f"status.js: the game has no {', '.join(unknown) or hero}")


def hero_texts(kind, extracted, heroes):
    """A JavaScript module of texts from the hots-data crate: the heroes' talents, their
    abilities and quests, or the vehicles' abilities (of no hero)."""
    return subprocess.run(
        ["cargo", "run", "--quiet", "--release", "-p", "hots-data", "--",
         kind, "--extracted", str(extracted), *heroes],
        cwd=REPO, check=True, stdout=subprocess.PIPE, text=True,
    ).stdout


if __name__ == "__main__":
    main()
