// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An object on a diagram. Its name and the like are only in the object. */
public final class Placement extends Thing {
    public Double height() {
        return read("height", Double.class);
    }

    public Placement height(Double value) {
        put("height", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Placement id(String value) {
        put("id", value);
        return this;
    }

    /** Set once the object was opened on the diagram, to show what's in it. */
    public Inside inside() {
        return read("inside", Inside.class);
    }

    public Placement inside(Inside value) {
        put("inside", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public Placement object(String value) {
        put("object", value);
        return this;
    }

    public Style style() {
        return read("style", Style.class);
    }

    public Placement style(Style value) {
        put("style", value);
        return this;
    }

    public Double width() {
        return read("width", Double.class);
    }

    public Placement width(Double value) {
        put("width", value);
        return this;
    }

    public Double x() {
        return read("x", Double.class);
    }

    public Placement x(Double value) {
        put("x", value);
        return this;
    }

    public Double y() {
        return read("y", Double.class);
    }

    public Placement y(Double value) {
        put("y", value);
        return this;
    }

    /** Higher ones are in front. Equal ones go by id. */
    public Double z() {
        return read("z", Double.class);
    }

    public Placement z(Double value) {
        put("z", value);
        return this;
    }
}
