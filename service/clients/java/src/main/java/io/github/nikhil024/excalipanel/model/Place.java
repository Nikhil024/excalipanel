// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Where on a diagram. */
public final class Place extends Thing {
    public String diagram() {
        return read("diagram", String.class);
    }

    public Place diagram(String value) {
        put("diagram", value);
        return this;
    }

    /** The proposal that it's about. Without it it's about how things are now. */
    public String draft() {
        return read("draft", String.class);
    }

    public Place draft(String value) {
        put("draft", value);
        return this;
    }

    /** The object on the diagram that it goes along with. Without it it's in an empty place. */
    public String object() {
        return read("object", String.class);
    }

    public Place object(String value) {
        put("object", value);
        return this;
    }

    /** From 0 to 1 over the object's box, where the upper right corner is what's usual, or a place on the diagram. */
    public Double x() {
        return read("x", Double.class);
    }

    public Place x(Double value) {
        put("x", value);
        return this;
    }

    public Double y() {
        return read("y", Double.class);
    }

    public Place y(Double value) {
        put("y", value);
        return this;
    }
}
