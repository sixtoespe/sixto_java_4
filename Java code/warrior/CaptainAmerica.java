
package warrior;

public class CaptainAmerica extends Warrior {
    private int minHealth = 80;
    private int bonusHealth = 200;
    private int minStrength = 75;
    private int bonusStrength = 100;
    private int minDexterity = 50;
    private int bonusDexterity = 50;

    public CaptainAmerica() {
        super(); // required and must be first
        setHealth(minHealth + randNum.nextInt(bonusHealth)); // 80 - 279
        setStrength(minStrength + randNum.nextInt(bonusStrength)); // 75 - 174
        setDexterity(minDexterity + randNum.nextInt(bonusDexterity)); // 50 - 99
        setType("Captain America");
        setCatchphrase("I can do this all day.");
    } // constructor
    
} // class
