Feature: Save roundtrip
  Saving through the real START -> SAVE flow persists world state across a cold process restart.

  Scenario: real START SAVE followed by reboot restores world state identically
    Given a postgame save
    And the save has 88888 money
    And the save starts on SaffronCity at (24,39)
    When the game boots from the save
    And the player saves the game via START
    And the game is rebooted from the save
    Then the saved state matches the pre-save snapshot
    And the screen is overworld
