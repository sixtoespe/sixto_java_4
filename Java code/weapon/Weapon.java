
package weapon;
import warrior.*;
import armour.*;
import java.util.Random;

public abstract class Weapon {
    protected String type;
    protected int baseDamage;
    protected int dexterityCost;
    protected Random randNum = new Random();

    public Weapon() {};

    //===============>>
    //== getters ==>>
    public String getType() {
        return this.type;
    } // getType
    
    public int getBaseDamage() {
        return this.baseDamage;
    } // getBaseDamage()

    public int getDexterityCost() {
        return this.dexterityCost;
    } // getDexterityCost()

    // polymorphic example: every Marvel weapon strikes in its own way
    public abstract int strike(Warrior player, Armour armour, int attackChoice); // strike()

    //===============>>
    //== setters ==>>
    public void setType(String type) {
        this.type = type;
    } // setType()

    public void setBaseDamage(int baseDamage) {
        this.baseDamage = baseDamage;
    } // setBaseDamage()

    public void setDexterityCost(int dexterityCost) {
        this.dexterityCost = dexterityCost;
    } // setDexterityCost()
    
} // class
