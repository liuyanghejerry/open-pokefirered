Feature: Post-game (二周目) and side-quest gates
  FireRed post-game flags gate Oak's Route 1 interception, Lorelei's Four Island
  absence at Indigo Plateau, Cerulean Cave access, and the National Diploma.

  Scenario: the champion walks out to Route 1 without Oak's interception
    Given a champion save
    When the game boots from the save
    Then the party has 6 Pokemon
    And the flag FLAG_SYS_GAME_CLEAR is set
    When the player walks north out of Pallet Town
    Then the player is on Route1
    And no story script intercepts the player

  Scenario: Indigo Plateau guard blocks League rematch while Lorelei is on Four Island
    Given a pre-sapphire national dex save
    And the save starts on IndigoPlateau_PokemonCenter_1F at (7,5)
    When the game boots from the save
    And the player talks to the Indigo League guard
    Then the guard blocks entry because Lorelei is absent

  Scenario: completing Celio's Network Machine opens Cerulean Cave and National Diploma works
    Given a postgame save
    And the save has a complete National Pokedex
    And the save starts on CeruleanCity at (3,13)
    When the game boots from the save
    Then the flag FLAG_SYS_CAN_LINK_WITH_RS is set
    And the Cerulean Cave entrance is unguarded

  Scenario: Game Freak Designer awards the National Diploma at 380 non-event species
    Given a postgame save
    And the save has a complete National Pokedex
    And the save starts on CeladonCity_Condominiums_3F at (3,9)
    When the game boots from the save
    And the player talks to the Game Freak Designer
    Then the National Diploma was awarded
    And the screen is overworld
