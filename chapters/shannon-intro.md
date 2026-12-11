# Shannon · Introduction

## Design the communication interface before selecting a code

A source selects a message; an encoder supplies a channel-compatible signal; a receiver estimates the message and gives a reconstruction to the destination. The mathematics starts with a set of possible selections and an accuracy requirement, not an interpretation of why anyone wanted a particular message. That abstraction is useful when the same storage or transmission mechanism must support many applications. It does not establish that semantic accuracy, deadlines, or consequences of errors are unimportant. Those requirements decide which mathematical problem corresponds to actual delivery.

**Worked check.** A lab transmits one of four equally possible sampling schedules followed by one of eight equally possible reporting configurations. If they are independent and every pair is allowed, there are 32 possibilities, so a fixed design needs five bits per transaction. Summing log₂4 and log₂8 gives the same result. If only eight particular pairs are allowed, three bits suffice with a shared enumeration. Neither number is the physical link's bit rate; that also needs a transaction rate, plus any coding and overhead.
