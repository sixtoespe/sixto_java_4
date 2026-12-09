
import utility.*;
import warrior.*;
import weapon.*;
import armour.*;
import java.util.Scanner;
import java.util.Random;

public class Battle {
    // general objects
    private static Scanner sInput = new Scanner(System.in);
    private static Scanner nInput = new Scanner(System.in);
    private static Random randNum = new Random();

    // hero/villain objects
    private static Warrior hero; // non-instantiated!
    private static Weapon hWeapon; 
    private static Armour hArmour;
    private static Warrior villain;
    private static Weapon vWeapon;
    private static Armour vArmour;

    // general objects
    private static Printer ink = new Printer();
    private static Validator vlad = new Validator();

    // vars
    private static boolean gameOver = false;
    private static boolean isHeroTurn = true;
    private static boolean goodPick = false;
    private static boolean newGame = true; // controls the play again loop
    private static int attackChoice;
    private static int rawDamage; // damage BEFORE the armour reduces it
    private static int damage; // damage AFTER the armour reduces it
    private static int armourBefore;
    private static String winner = "";
    private static int minChoice = 1;
    private static int maxChoice = 3;
    private static int choice;
    private static int round;
    private static int battleNumber = 0;

    // starting values (used for the health and armour bars)
    private static int heroMaxHealth;
    private static int heroMaxArmour;
    private static int villainMaxHealth;
    private static int villainMaxArmour;

    public static void main(String[] args) {
        ink.welcome();

        //====================>>
        //== Play Again Loop
        while(newGame) {
            resetGame();
            battleNumber++;
            ink.newBattle(battleNumber);

            //===========================>>
            //===== Hero Setup =====>>

            // warrior
            ink.warriorMenu(); // prints the hero menu
            while (!goodPick) {
                choice = vlad.val(minChoice, maxChoice);
                if(choice != 0) {
                    createWarrior(choice);
                    goodPick = true;
                }
                else {
                    ink.warriorMenu(); 
                    goodPick = false;
                }
            } // while
            goodPick = false;

            // weapon
            ink.weaponMenu(); // prints the weapon menu
            while (!goodPick) {
                choice = vlad.val(minChoice, maxChoice);
                if(choice != 0) {
                    createWeapon(choice);
                    goodPick = true;
                }
                else {
                    ink.weaponMenu(); 
                    goodPick = false;
                }
            } // while
            goodPick = false;

            // armour
            ink.armourMenu(); // prints the armour menu
            while (!goodPick) {
                choice = vlad.val(minChoice, maxChoice);
                if(choice != 0) {
                    createArmour(choice);
                    goodPick = true;
                }
                else {
                    ink.armourMenu(); 
                    goodPick = false;
                }
            } // while
            goodPick = false;

            isHeroTurn = !isHeroTurn;

            //==========================>>
            //===== Villain Setup =====>>

            // warrior
            choice = randNum.nextInt(3) + 1;
            createWarrior(choice);

            // weapon
            choice = randNum.nextInt(3) + 1;
            createWeapon(choice);

            // armour
            choice = randNum.nextInt(3) + 1;
            createArmour(choice);

            isHeroTurn = !isHeroTurn; // flip back to hero turn before game starts

            // remember the starting values for the bars
            heroMaxHealth = hero.getHealth();
            heroMaxArmour = hArmour.getProtectionAmount();
            villainMaxHealth = villain.getHealth();
            villainMaxArmour = vArmour.getProtectionAmount();
            
            // prints our hero and villain stats!
            ink.stats(hero, hWeapon, hArmour, villain, vWeapon, vArmour);

            //====================>>
            //== Main Game Loop
            while(!gameOver) {
                if(isHeroTurn) { // hero turn
                    round++;
                    ink.roundHeader(round);
                    ink.turnHeader(hero.getType(), true);

                    // validates the attack type
                    ink.attackMenu();
                    while (!goodPick) {
                        attackChoice = vlad.val(minChoice, maxChoice);
                        if(attackChoice != 0) {
                            goodPick = true;
                        }
                        else {
                            ink.attackMenu();
                            goodPick = false;
                        }
                    } // while
                    goodPick = false;

                    ink.attackAnnounce(hero.getType(), hWeapon.getType(), attackChoice, true);
                    rawDamage = hWeapon.strike(hero, hArmour, attackChoice);
                    damage = vArmour.damageReduction(rawDamage); // armour takes some off the damage
                    
                    if(rawDamage > 0) {
                        ink.hitResult(villain.getType(), vArmour.getType(), rawDamage, damage);
                        armourBefore = vArmour.getProtectionAmount();
                        vArmour.setArmourEffectiveness(damage); // calls the polymorphic method in the child
                        if(armourBefore != vArmour.getProtectionAmount()) {
                            ink.armourDamaged(villain.getType(), vArmour.getType(), 
                                armourBefore, vArmour.getProtectionAmount());
                        }
                        villain.takeHealth(damage);
                        if(villain.getHealth() <= 0) {
                            winner = "Hero";
                            gameOver = true;
                        }
                    }
                    else {
                        ink.missResult(villain.getType());
                    }
                    isHeroTurn = !isHeroTurn;
                }
                else { // villain turn
                    ink.turnHeader(villain.getType(), false);
                    attackChoice = randNum.nextInt(3) + 1;

                    ink.attackAnnounce(villain.getType(), vWeapon.getType(), attackChoice, false);
                    rawDamage = vWeapon.strike(villain, vArmour, attackChoice);
                    damage = hArmour.damageReduction(rawDamage); // armour takes some off the damage
                    
                    if(rawDamage > 0) {
                        ink.hitResult(hero.getType(), hArmour.getType(), rawDamage, damage);
                        armourBefore = hArmour.getProtectionAmount();
                        hArmour.setArmourEffectiveness(damage); // reduces the hero armour effectiveness
                        if(armourBefore != hArmour.getProtectionAmount()) {
                            ink.armourDamaged(hero.getType(), hArmour.getType(), 
                                armourBefore, hArmour.getProtectionAmount());
                        }
                        hero.takeHealth(damage);
                        if(hero.getHealth() <= 0) {
                            winner = "Villain";
                            gameOver = true;
                        }
                    }
                    else {
                        ink.missResult(hero.getType());
                    }
                    isHeroTurn = !isHeroTurn;
                }
                // print turn stats
                ink.turnStats(hero, hArmour, heroMaxHealth, heroMaxArmour, 
                    villain, vArmour, villainMaxHealth, villainMaxArmour);
            } // while()

            ink.thankYou(winner, hero, villain);

            //====================>>
            //== Play Again?
            ink.playAgainMenu();
            while (!goodPick) {
                choice = vlad.val(1, 2);
                if(choice != 0) {
                    newGame = (choice == 1); // 1 = play again, 2 = quit
                    goodPick = true;
                }
                else {
                    ink.playAgainMenu();
                    goodPick = false;
                }
            } // while
            goodPick = false;
        } // play again loop

        ink.goodbye();
    } // main

    // helper methods

    // puts every game variable back to its starting value for a new battle
    private static void resetGame() {
        gameOver = false;
        isHeroTurn = true;
        goodPick = false;
        newGame = true;
        attackChoice = 0;
        rawDamage = 0;
        damage = 0;
        armourBefore = 0;
        winner = "";
        round = 0;
        heroMaxHealth = 0;
        heroMaxArmour = 0;
        villainMaxHealth = 0;
        villainMaxArmour = 0;   
        
        // null our game objects so we can create new ones for the next battle
        hero = null;
        hWeapon = null;
        hArmour = null;
        villain = null;
        vWeapon = null;
        vArmour = null; 
    } // resetGame()

    private static void createWarrior(int choice) {
        switch (choice) {
            case 1: // captain america / red skull
                if(isHeroTurn)
                    hero = new CaptainAmerica(); // object is now ready to use!
                else
                    villain = new RedSkull();
                break;
            case 2: // hulk / thanos
                if(isHeroTurn)
                    hero = new Hulk();
                else
                    villain = new Thanos();
                break;
            case 3: // spider-man / loki
                if(isHeroTurn) {
                    hero = new SpiderMan();
                }
                else {
                    villain = new Loki();
                }
                break;
            default:
                // oops
                break;
        } // switch
    } // createWarrior()

    private static void createWeapon(int choice) {
        switch (choice) {
            case 1: // vibranium shield
                if(isHeroTurn)
                    hWeapon = new VibraniumShield();
                else
                    vWeapon = new VibraniumShield();
                break;
            case 2: // repulsor gauntlet
                if(isHeroTurn)
                    hWeapon = new RepulsorGauntlet();
                else 
                    vWeapon = new RepulsorGauntlet();
                break;
            case 3: // mjolnir
                if(isHeroTurn)
                    hWeapon = new Mjolnir();
                else
                    vWeapon = new Mjolnir();
                break;
            default:
                // oops
                break;
        } // switch
    } // createWeapon()

    private static void createArmour(int choice) {
        switch (choice) {
            case 1: // nano suit
                if(isHeroTurn)
                    hArmour = new NanoSuit();
                else
                    vArmour = new NanoSuit();
                break;
            case 2: // vibranium weave
                if(isHeroTurn)
                    hArmour = new VibraniumWeave();
                else 
                    vArmour = new VibraniumWeave();
                break;
            case 3: // hulkbuster
                if(isHeroTurn)
                    hArmour = new Hulkbuster();
                else
                    vArmour = new Hulkbuster();
                break;
            default:
                // oops
                break;
        } // switch
    } // createArmour()
} // class
