package com.admerpro.test_multifile;

import com.admerpro.test_multifile.messages.Messages;

// This class also calls a method declared in another file.
public class FirstMultifile {
    public static void printMessage() {
        System.out.println(Messages.firstGreeting());
    }

    public static int calculate(int value) {
        return SecondMutlifile.doubleValue(value);
    }
}
