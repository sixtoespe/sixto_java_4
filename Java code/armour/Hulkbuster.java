
package armour;

public class Hulkbuster extends Armour {
    // attrs
    private int protectionAmount = 100; // 10
    private int dexterityCost = 30;
    private final int CRIT_DAMAGE = 75;

    // constructor
    public Hulkbuster() {
        super();
        super.setProtectionAmount(protectionAmount);
        super.setDexterityCost(dexterityCost);
        super.setType("Hulkbuster Armour");
    } // constructor()

    public void setArmourEffectiveness(int damage) {
        if(damage >= CRIT_DAMAGE) {
            this.protectionAmount -= randNum.nextInt(20) + 9; // 9 - 28
            super.setProtectionAmount(this.protectionAmount);
        }
    } // setArmourEffectiveness()
    
} // class
