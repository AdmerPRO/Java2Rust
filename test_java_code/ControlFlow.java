package test_java_code;

// Conditions, loops, and jumps are translated into Rust control flow.
public class ControlFlow {
    public static void main(String[] args) {
        int score = 75;
        if (score >= 90) {
            System.out.println("grade = A");
        } else if (score >= 60) {
            System.out.println("grade = B");
        } else {
            System.out.println("grade = C");
        }

        // Logical AND, OR, and NOT can be combined with comparisons.
        boolean enabled = true;
        boolean blocked = false;
        if (score >= 60 && enabled) {
            System.out.println("AND = true");
        }
        if (score >= 90 || enabled) {
            System.out.println("OR = true");
        }
        if (!blocked) {
            System.out.println("NOT = true");
        }
        if ((score >= 60 && enabled) || !blocked) {
            System.out.println("combined = true");
        }

        // Short-circuit evaluation prevents division by zero.
        int zero = 0;
        if (zero != 0 && 10 / zero > 1) {
            System.out.println("unreachable AND branch");
        }
        if (zero == 0 || 10 / zero > 1) {
            System.out.println("short circuit = safe");
        }

        // Continue skips even numbers; break exits before printing five.
        for (int i = 0; i < 6; i++) {
            if (i % 2 == 0) continue;
            if (i == 5) break;
            System.out.println("for = " + i);
        }

        int n = 0;
        while (n < 2) {
            System.out.println("while = " + n);
            n++;
        }

        // A do-while loop executes its body at least once.
        do {
            n--;
            if (n == 1) continue;
            System.out.println("do = " + n);
        } while (n > 0);
    }
}
