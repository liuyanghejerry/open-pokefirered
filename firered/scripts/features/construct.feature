Feature: Constructed saves
  SaveBuilder mutates a canonical FireRed save template so scenarios can
  boot straight into exact Gen-3 party stats, money, flags, items, and coordinates.

  Scenario: a constructed save boots straight into the built world state
    Given a constructed save
    And the save has 65000 money
    And the save has 20 ULTRA_BALL
    And the save has the flag FLAG_BADGE01_GET
    And the save starts on PalletTown at (6,8)
    When the game boots from the save
    Then the player is on PalletTown
    And the player is at (6,8)
    And the player has 65000 money
    And the bag contains 20 ULTRA_BALL
    And the flag FLAG_BADGE01_GET is set
    And the screen is overworld

  Scenario: a constructed party matches computed Gen-3 levels and species
    Given a constructed save
    And the save has a Charizard at level 36
    And the save has a Squirtle at level 7
    When the game boots from the save
    Then the party has 2 Pokemon
    And the party contains a Squirtle
    And the party leader is level 36
