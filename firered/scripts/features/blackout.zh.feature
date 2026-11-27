# language: zh-CN
功能: 战斗全灭恢复
  场景: 全队倒下后回到治疗点且全员回满HP
    假如 a booted game
    并且 the player has a Rattata at level 2
    当 the player triggers a wild battle on CeruleanCave_1F
    并且 the player fights until the battle ends
    并且 the whiteout settles
    那么 the player is on PalletTown_PlayersHouse_1F
    并且 the party is fully healed
