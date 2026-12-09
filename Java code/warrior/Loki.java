
package warrior;

public class Loki extends Warrior {
    private int minHealth = 80;
    private int bonusHealth = 100;
    private int minStrength = 75;
    private int bonusStrength = 100;
    private int minDexterity = 200;
    private int bonusDexterity = 100;

    public Loki() {
        super(); // required and must be first
        setHealth(minHealth + randNum.nextInt(bonusHealth)); // 80 - 179
        setStrength(minStrength + randNum.nextInt(bonusStrength)); // 75 - 174
        setDexterity(minDexterity + randNum.nextInt(bonusDexterity)); // 200 - 299
        setType("Loki");
        setCatchphrase("I am burdened with glorious purpose.");
    } // constructor
    
} // class
