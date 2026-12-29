// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Where the marker is. */
public final class Anchor extends Thing {
    public String diagram() {
        return read("diagram", String.class);
    }

    public Anchor diagram(String value) {
        put("diagram", value);
        return this;
    }

    /** The proposal that it's about. Nothing for how things are now. */
    public String draft() {
        return read("draft", String.class);
    }

    public Anchor draft(String value) {
        put("draft", value);
        return this;
    }

    /** The object that it's on, which it goes along with. Nothing if it's in an empty place. */
    public String object() {
        return read("object", String.class);
    }

    public Anchor object(String value) {
        put("object", value);
        return this;
    }

    /** From 0 to 1 over the object's box, or a place on the diagram. */
    public Double x() {
        return read("x", Double.class);
    }

    public Anchor x(Double value) {
        put("x", value);
        return this;
    }

    public Double y() {
        return read("y", Double.class);
    }

    public Anchor y(Double value) {
        put("y", value);
        return this;
    }
}
