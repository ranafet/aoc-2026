package gay.config.ran.aoc2026;

import java.io.IOException;
import java.util.ArrayList;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;

public class Robot {
    private Instruction[] instructions;
    private int cursorPosition;
    private Instruction[] parseInstructions(String sequence) throws IllegalStateException {
        ArrayList<Instruction> cmdSeq = new ArrayList<>();
        for (int i = 0; i < sequence.length(); i++) {
            char cursor = sequence.charAt(i);
            cmdSeq.add(switch (cursor) {
                case 'r' -> Instruction.RED;
                case 'o' -> Instruction.ORANGE;
                case 'y' -> Instruction.YELLOW;
                case 'g' -> Instruction.BLUE;
                case 'v' -> Instruction.VIOLET;
                default -> throw new IllegalStateException("Invalid instruction");
            });
        }

        return cmdSeq.toArray(new Instruction[0]);
    }

    private Instruction[] loadInstructionsFromFile(String instructionFilePath) throws IOException, IllegalStateException {
        String sequence = Files.readString(Path.of(instructionFilePath), StandardCharsets.UTF_8);
        return parseInstructions(sequence);
    }

    public Robot(String instructionFilePath) throws IOException, IllegalStateException {
        this.instructions = loadInstructionsFromFile(instructionFilePath);
        cursorPosition = 0;
    }

    public int getCursorPosition() {
        return cursorPosition;
    }

    protected int moveForward(int steps) {
        cursorPosition += steps;
        return cursorPosition;
    }

    protected int moveBackwards(int steps) {
        cursorPosition -= steps;
        return  cursorPosition;
    }

    public int computeTravelledDistance() {
        return 0;
    }
}
