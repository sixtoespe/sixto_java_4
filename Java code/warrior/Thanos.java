
package warrior;

public class Thanos extends Warrior {
    private int minHealth = 80;
    private int bonusHealth = 200;
    private int minStrength = 75;
    private int bonusStrength = 150;
    private int minDexterity = 50;
    private int bonusDexterity = 100;

    public Thanos() {
        super(); // required and must be first
        setHealth(minHealth + randNum.nextInt(bonusHealth)); // 80 - 279
        setStrength(minStrength + randNum.nextInt(bonusStrength)); // 75 - 224
        setDexterity(minDexterity + randNum.nextInt(bonusDexterity)); // 50 - 149
        setType("Thanos");
        setCatchphrase("I am inevitable.");
    } // constructor
    
} // class
