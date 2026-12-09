
package weapon;

import warrior.Warrior;
import armour.Armour;

public class RepulsorGauntlet extends Weapon {
    private int baseDamage = 75;
    private int dexterityCost = 15;

    public RepulsorGauntlet() {
        super();
        setBaseDamage(baseDamage);
        setDexterityCost(dexterityCost);
        setType("Repulsor Gauntlet");
    } // constructor

    public int strike(Warrior player, Armour armour, int attackChoice) {
        int damage = 0;
        int hitChance = 54; // just to start!
        int roll = randNum.nextInt(97) + 1; // 1 - 97
        int finalHitChance = 
            hitChance + (this.dexterityCost - player.getDexterity() / 10) 
            + (armour.getDexterityCost() / 10) + (attackChoice * 2);

        if(roll >= (finalHitChance)) {
            damage = this.baseDamage + (player.getStrength() / 10) + randNum.nextInt(15);
        }
        else {
            damage = 0;
        }
        return damage;
    } // strike()

} // class
