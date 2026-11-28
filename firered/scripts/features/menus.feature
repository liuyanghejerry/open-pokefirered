Feature: Start menu and options
  Real button navigation through START -> POKéMON, OPTION, and EXIT.

  Scenario: the party submenu opens and EXIT restores overworld control
    Given a booted game
    And the player has a Bulbasaur at level 5
    Given the pause menu is open
    When the player selects POKéMON from START
    Then the screen is party
    When the player backs out to START
    Then the screen is start-menu
    When the player closes START via EXIT
    Then the screen is overworld

  Scenario: the text speed option takes effect and persists
    Given a booted game
    And the player has a Bulbasaur at level 5
    When the player opens OPTION and toggles text speed
    Then the text speed has changed and persists
    And the screen is overworld

  Scenario: Pallet Town reports live NPCs over the debug protocol
    Given a champion save
    When the game boots from the save
    Then the engine reports NPCs on the current map
