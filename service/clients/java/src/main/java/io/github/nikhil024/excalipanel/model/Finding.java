// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that's worth a look. It's worked out by fixed rules from the model, so asking again gives the same. */
public final class Finding extends Thing {
    /** What one can do about it. */
    public String advice() {
        return read("advice", String.class);
    }

    public Finding advice(String value) {
        put("advice", value);
        return this;
    }

    /** The channel that it's about, if it's about one. */
    public Part channel() {
        return read("channel", Part.class);
    }

    public Finding channel(Part value) {
        put("channel", value);
        return this;
    }

    public List<String> connections() {
        return readList("connections", String.class);
    }

    public Finding connections(List<String> value) {
        put("connections", value);
        return this;
    }

    /** How many there are of what's counted, and from how many on it's found. Only of rules with a limit. */
    public Long count() {
        return read("count", Long.class);
    }

    public Finding count(Long value) {
        put("count", value);
        return this;
    }

    /** Stays the same for as long as it's about the same. */
    public String key() {
        return read("key", String.class);
    }

    public Finding key(String value) {
        put("key", value);
        return this;
    }

    public LeftAsItIs left() {
        return read("left", LeftAsItIs.class);
    }

    public Finding left(LeftAsItIs value) {
        put("left", value);
        return this;
    }

    public Long limit() {
        return read("limit", Long.class);
    }

    public Finding limit(Long value) {
        put("limit", value);
        return this;
    }

    /** The objects it's about, the most important first. For a ring these are its things in their order. */
    public List<Part> objects() {
        return readList("objects", Part.class);
    }

    public Finding objects(List<Part> value) {
        put("objects", value);
        return this;
    }

    public Rule rule() {
        return read("rule", Rule.class);
    }

    public Finding rule(Rule value) {
        put("rule", value);
        return this;
    }

    public Severity severity() {
        return read("severity", Severity.class);
    }

    public Finding severity(Severity value) {
        put("severity", value);
        return this;
    }

    /** Who looks after it. */
    public Part team() {
        return read("team", Part.class);
    }

    public Finding team(Part value) {
        put("team", value);
        return this;
    }

    /** What was found, in one line. */
    public String title() {
        return read("title", String.class);
    }

    public Finding title(String value) {
        put("title", value);
        return this;
    }

    /** Why it's as severe as that. */
    public String why() {
        return read("why", String.class);
    }

    public Finding why(String value) {
        put("why", value);
        return this;
    }
}
