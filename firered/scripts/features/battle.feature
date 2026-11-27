Feature: Wild battle flow
  Real grass/cave encounters resolve cleanly through all four exit paths:
  escape, victory EXP, ball capture, and whiteout recovery.

  Scenario: running away leaves the player where the encounter started
    Given a booted game
    And the player has a Zapdos at level 50
    When the player triggers a wild battle on Route1
    And the player runs from the battle
    Then the screen is overworld
    And the player has not moved from the battle tile

  Scenario: winning a wild battle grants experience
    Given a booted game
    And the player has a Charmander at level 12
    And the leader's experience is recorded
    When the player triggers a wild battle on Route1
    And the player fights until the battle ends
    Then the leader has gained experience
    And the screen is overworld

  Scenario: throwing Ultra Balls from the battle bag catches a wild Pokemon
    Given a booted game
    And the player has a Bulbasaur at level 12
    And the player has 20 ULTRA_BALL
    When the player triggers a wild battle on Route1
    And the player throws up to 20 ULTRA_BALL
    Then the party has 2 Pokemon
    And the bag has fewer than 20 ULTRA_BALL
    And the screen is overworld

  Scenario: a total party knockout whites out to the heal point fully healed
    Given a booted game
    And the player has a Rattata at level 2
    When the player triggers a wild battle on CeruleanCave_1F
    And the player fights until the battle ends
    And the whiteout settles
    Then the player is on PalletTown_PlayersHouse_1F
    And the party is fully healed
    And the screen is overworld
