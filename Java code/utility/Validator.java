
package utility;

import java.util.Scanner;
import java.util.InputMismatchException;

public class Validator {
    private Scanner input = new Scanner(System.in);

    // colors for the error messages
    private final String RESET = "\u001B[0m";
    private final String RED = "\u001B[31m";
    private final String BOLD = "\u001B[1m";

    public Validator() {}

    // takes in a number, checks the data type AND the range
    // returns the number if it is good, or 0 if it is bad
    public int val(int min, int max) {
        int choice = 0;

        try { // runs code that can crash an app
             choice = input.nextInt();
             if(choice >= min && choice <= max) {
                return choice; // returns 1, 2 or 3
             }
             else {
                System.out.printf(RED + BOLD + "%n  [!] Invalid choice! Pick a number between %d and %d.%n%n" + RESET, min, max);
                choice = 0;
             }
        }
        catch(InputMismatchException e) { // catches errors
            System.out.println(RED + BOLD + "\n  [!] NUMBERS ONLY - no strings allowed!\n" + RESET);
                choice = 0;
        }
        catch(Exception e) {
            System.out.println(RED + "Something is wrong with the multiverse" + RESET);
        }
        finally { // always runs if there is no return
            input.nextLine(); // clears the scanner object
        }

        return choice;
    } // val()

} // class
