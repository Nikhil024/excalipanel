// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What was done in some days, by what kind of deed it was and by what kind of record was touched. */
public final class ByType extends Thing {
    /** How much the server did by itself. That's in none of the other numbers. */
    public Long byItself() {
        return read("byItself", Long.class);
    }

    public ByType byItself(Long value) {
        put("byItself", value);
        return this;
    }

    public List<Often> deeds() {
        return readList("deeds", Often.class);
    }

    public ByType deeds(List<Often> value) {
        put("deeds", value);
        return this;
    }

    /** What was done in proposals isn't in here until they're merged. */
    public List<Counted> kinds() {
        return readList("kinds", Counted.class);
    }

    public ByType kinds(List<Counted> value) {
        put("kinds", value);
        return this;
    }

    /** The day that it is where the server is. */
    public String today() {
        return read("today", String.class);
    }

    public ByType today(String value) {
        put("today", value);
        return this;
    }

    /** How much people and programs did. */
    public Long total() {
        return read("total", Long.class);
    }

    public ByType total(Long value) {
        put("total", value);
        return this;
    }
}
