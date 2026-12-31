// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What makes a task of a comment. It's done once the comment is resolved. */
public final class Task extends Thing {
    /** Who made a task of it. */
    public String by() {
        return read("by", String.class);
    }

    public Task by(String value) {
        put("by", value);
        return this;
    }

    /** Until when, as in 2027-01-31. */
    public String day() {
        return read("day", String.class);
    }

    public Task day(String value) {
        put("day", value);
        return this;
    }

    /** What they're called. */
    public String name() {
        return read("name", String.class);
    }

    public Task name(String value) {
        put("name", value);
        return this;
    }

    /** Whose it is. Nobody's yet if it isn't there. */
    public String to() {
        return read("to", String.class);
    }

    public Task to(String value) {
        put("to", value);
        return this;
    }
}
