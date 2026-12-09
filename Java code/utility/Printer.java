package utility;
import warrior.*;
import weapon.*;
import armour.*;

public class Printer {
    public final String RESET = "\u001B[0m";
    public final String BOLD = "\u001B[1m";
    public final String RED = "\u001B[31m";
    public final String GREEN = "\u001B[32m";
    public final String YELLOW = "\u001B[33m";
    public final String CYAN = "\u001B[36m";
    public final String BLUE = "\u001B[34m";
    public final String MAGENTA = "\u001B[35m";
    public final String WHITE = "\u001B[37m";
    public final String GRAY = "\u001B[90m";
    // System.out.println(RED + "Error: Invalid input!" + RESET);

    public void welcome() {
        System.out.println(RED);
        System.out.println(" __  __     _     ____  __     __ _____  _     ");
        System.out.println("|  \\/  |   / \\   |  _ \\ \\ \\   / /| ____|| |    ");
        System.out.println("| |\\/| |  / _ \\  | |_) | \\ \\ / / |  _|  | |    ");
        System.out.println("| |  | | / ___ \\ |  _ <   \\ V /  | |___ | |___ ");
        System.out.println("|_|  |_|/_/   \\_\\|_| \\_\\   \\_/   |_____||_____|");
        System.out.println(GREEN);
        System.out.println("__        __    _     ____   ____   ___  __  __ ");
        System.out.println("\\ \\      / /   / \\   |  _ \\ / ___| |_ _||  \\/  |");
        System.out.println(" \\ \\ /\\ / /   / _ \\  | |_) |\\___ \\  | | | |\\/| |");
        System.out.println("  \\ V  V /   / ___ \\ |  _ <  ___) | | | | |  | |");
        System.out.println("   \\_/\\_/   /_/   \\_\\|_| \\_\\|____/ |___||_|  |_|");
        System.out.println(RESET);
        System.out.println(YELLOW + "Assemble your hero. Gear up. Defeat the villain!" + RESET);
    } // welcome

    public void newBattle(int battleNumber) {
        System.out.println();
        System.out.println(YELLOW + "***** BATTLE #" + battleNumber + " *****" + RESET);
    } // newBattle()

    public void warriorMenu() {
        System.out.println();
        System.out.println(CYAN + "STEP 1: CHOOSE YOUR HERO" + RESET);
        System.out.println(CYAN);
        System.out.println("        .-\"\"\"\"\"\"\"\"-.");
        System.out.println("      .'  .------.  '.");
        System.out.println("     /   /  .--.  \\   \\");
        System.out.println("    |   |  ( *  )  |   |");
        System.out.println("     \\   \\  '--'  /   /");
        System.out.println("      '.  '------'  .'");
        System.out.println("        '-.______.-'");
        System.out.println(GREEN);
        System.out.println("1) Captain America");
        System.out.println("2) Hulk");
        System.out.println("3) Spider-Man");
        System.out.print("Enter your choice (1-3): ");
    } // warriorMenu()

    public void weaponMenu() {
        System.out.println();
        System.out.println(CYAN + "STEP 2: CHOOSE YOUR WEAPON" + RESET);
        System.out.println(YELLOW);
        System.out.println("   .-------------------.");
        System.out.println("   |  _ _ _ _ _ _ _ _  |");
        System.out.println("   '-------------------'");
        System.out.println("            | |");
        System.out.println("            | |");
        System.out.println("            | |");
        System.out.println("            |_|");
        System.out.println(BLUE);
        System.out.println("1) Vibranium Shield");
        System.out.println("2) Repulsor Gauntlet");
        System.out.println("3) Mjolnir");
        System.out.print("Enter your choice (1-3): ");
    } // weaponMenu()

    public void armourMenu() {
        System.out.println();
        System.out.println(CYAN + "STEP 3: CHOOSE YOUR ARMOUR" + RESET);
        System.out.println(MAGENTA);
        System.out.println("1) Nano Suit");
        System.out.println("2) Vibranium Weave");
        System.out.println("3) Hulkbuster Armour");
        System.out.print("Enter your choice (1-3): ");
    } // armourMenu()

    // the name of each attack type (used in the menu AND the turn printing)
    public String attackName(int attackChoice) {
        switch (attackChoice) {
            case 1:
                return "Quick Strike";
            case 2:
                return "Power Strike";
            default:
                return "Ultimate Move";
        }
    } // attackName()

    public void attackMenu() {
        System.out.println();
        System.out.println(YELLOW + "CHOOSE YOUR ATTACK:" + BOLD);
        System.out.println(RED + "1) Quick Strike: 50% chance to hit, low damage" + RESET);
        System.out.println(RESET + "2) Power Strike: 70% chance to hit, medium damage" + RESET);
        System.out.println(BLUE + "3) Ultimate Move: 80% chance to hit, high damage" + RESET);
        System.out.print("Enter your choice (1-3): ");
    } // attackMenu()

    public void playAgainMenu() {
        System.out.println();
        System.out.println(CYAN + "PLAY AGAIN?" + WHITE);
        System.out.println("1) Play again");
        System.out.println("2) Quit");
        System.out.print("Enter your choice (1-2): "+ RESET);
    } // playAgainMenu()

    public void stats(Warrior player, Weapon pWeapon, Armour pArmour, 
            Warrior enemy, Weapon eWeapon, Armour eArmour) {
        // hero stats
        System.out.println();
        System.out.println(CYAN + "===== HERO: " + player.getType() + " =====" + RESET);
        System.out.println("\"" + player.getCatchphrase() + "\"");
        System.out.printf("Health:    %13d%n", player.getHealth());
        System.out.printf("Strength:  %13d%n", player.getStrength());
        System.out.printf("Dexterity: %13d%n%n", player.getDexterity());
        System.out.printf("Weapon: %s%n", pWeapon.getType());
        System.out.printf("Base damage:    %8d%n", pWeapon.getBaseDamage());
        System.out.printf("Dexterity cost: %8d%n%n", pWeapon.getDexterityCost());
        System.out.printf("Armour: %s%n", pArmour.getType());
        System.out.printf("Protection:     %8d%n%n", pArmour.getProtectionAmount());

        System.out.println(YELLOW + "---------- VS ----------" + RESET);

        // villain stats
        System.out.println();
        System.out.println(RED + "===== VILLAIN: " + enemy.getType() + " =====" + RESET);
        System.out.println("\"" + enemy.getCatchphrase() + "\"");
        System.out.printf("Health:    %13d%n", enemy.getHealth());
        System.out.printf("Strength:  %13d%n", enemy.getStrength());
        System.out.printf("Dexterity: %13d%n%n", enemy.getDexterity());
        System.out.printf("Weapon: %s%n", eWeapon.getType());
        System.out.printf("Base damage:    %8d%n", eWeapon.getBaseDamage());
        System.out.printf("Dexterity cost: %8d%n%n", eWeapon.getDexterityCost());
        System.out.printf("Armour: %s%n", eArmour.getType());
        System.out.printf("Protection:     %8d%n%n", eArmour.getProtectionAmount());
    } // stats()

    public void roundHeader(int round) {
        System.out.println();
        System.out.println(YELLOW + "===== ROUND " + round + " =====" + RESET);
    } // roundHeader()

    public void turnHeader(String name, boolean isHero) {
        if(isHero) {
            System.out.println();
            System.out.println(CYAN + ">> YOUR TURN: " + name + RESET);
            System.out.println(CYAN +"-----------------------------");
        }
        else {
            System.out.println();
            System.out.println(RED + ">> ENEMY TURN: " + name + RESET);
            System.out.println(RED +"-----------------------------" + RESET);
        }
    } // turnHeader()

    public void attackAnnounce(String attacker, String weapon, int attackChoice, boolean isHero) {
        System.out.println();
        System.out.printf("%s attacks with %s using %s!%n", attacker, weapon, attackName(attackChoice));
    } // attackAnnounce()

    public void hitResult(String defender, String armourType, int rawDamage, int dealt) {
        System.out.printf(GREEN + "HIT! %s's %s absorbed %d. Damage dealt: %d%n" + RESET, 
            defender, armourType, rawDamage - dealt, dealt);
    } // hitResult()

    public void missResult(String defender) {
        System.out.printf(YELLOW + "MISS! %s dodges the attack. No damage!%n" + RESET, defender);
    } // missResult()

    public void armourDamaged(String defender, String armourType, int before, int after) {
        System.out.printf(RED + "%s's %s was damaged! (%d -> %d)%n" + RESET, 
            defender, armourType, before, after);
    } // armourDamaged()

    public void turnStats(Warrior player, Armour pArmour, int pMaxHealth, int pMaxArmour, 
            Warrior enemy, Armour eArmour, int eMaxHealth, int eMaxArmour) {
        System.out.println();
        // hero stats
        System.out.println(CYAN + player.getType() + ":" + RESET);
        System.out.printf("Health: %d/%d%n", player.getHealth(), pMaxHealth);
        System.out.printf("Armour: %d/%d%n%n", pArmour.getProtectionAmount(), pMaxArmour);

        // villain stats
        System.out.println(RED + enemy.getType() + ":" + RESET);
        System.out.printf("Health: %d/%d%n", enemy.getHealth(), eMaxHealth);
        System.out.printf("Armour: %d/%d%n", eArmour.getProtectionAmount(), eMaxArmour);
    } // turnStats()

    public void thankYou(String winner, Warrior player, Warrior enemy) {
        System.out.println();
        if(winner.equals("Hero")) {
            System.out.println(GREEN + "VICTORY! " + player.getType() + " has defeated " + enemy.getType() + "!" + RESET);
        }
        else {
            System.out.println(RED + "DEFEAT! " + enemy.getType() + " has defeated " + player.getType() + "!" + RESET);
        }
    } // thankYou

    public void goodbye() {
        System.out.println();
        System.out.println(YELLOW + "Thanks for playing Marvel Warsim! Excelsior!" + RESET);
    } // goodbye()

} // class