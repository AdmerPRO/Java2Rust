package com.admerpro.test_multifile;

import static com.admerpro.test_multifile.math.Calculations.timesTwo;

// Keep the requested class name, including the Mutlifile spelling.
public class SecondMutlifile {
    public static void printMessage() {
        System.out.println("Hello from SecondMutlifile");
    }

    public static int doubleValue(int value) {
        return twice(value);
    }

    private static int twice(int value) {
        return timesTwo(value);
    }
}
