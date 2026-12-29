// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that was done to a landscape, all at once. */
public final class Event extends Thing {
    public Done deed() {
        return read("deed", Done.class);
    }

    public Event deed(Done value) {
        put("deed", value);
        return this;
    }

    /** The proposal that it was done in. */
    public String draft() {
        return read("draft", String.class);
    }

    public Event draft(String value) {
        put("draft", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Event id(String value) {
        put("id", value);
        return this;
    }

    /** What whoever did it called it. */
    public String label() {
        return read("label", String.class);
    }

    public Event label(String value) {
        put("label", value);
        return this;
    }

    public String landscape() {
        return read("landscape", String.class);
    }

    public Event landscape(String value) {
        put("landscape", value);
        return this;
    }

    /** What they were called then. */
    public String name() {
        return read("name", String.class);
    }

    public Event name(String value) {
        put("name", value);
        return this;
    }

    /** Whether that's a key, or an assistant that somebody let in. */
    public Boolean program() {
        return read("program", Boolean.class);
    }

    public Event program(Boolean value) {
        put("program", value);
        return this;
    }

    /** Why, if they said so. */
    public String reason() {
        return read("reason", String.class);
    }

    public Event reason(String value) {
        put("reason", value);
        return this;
    }

    /** How many records it touched, each once. None if that was in a proposal that's deleted by now. */
    public Long records() {
        return read("records", Long.class);
    }

    public Event records(Long value) {
        put("records", value);
        return this;
    }

    /** The revision that the landscape had after it. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public Event revision(Long value) {
        put("revision", value);
        return this;
    }

    /** What it's mostly about. */
    public About subject() {
        return read("subject", About.class);
    }

    public Event subject(About value) {
        put("subject", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public Event time(Long value) {
        put("time", value);
        return this;
    }

    /** Who did it. Missing if the server did it by itself, such as keeping a version each week. */
    public String user() {
        return read("user", String.class);
    }

    public Event user(String value) {
        put("user", value);
        return this;
    }

    /** What the landscape is called now. */
    public String within() {
        return read("within", String.class);
    }

    public Event within(String value) {
        put("within", value);
        return this;
    }
}
