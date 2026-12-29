// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What somebody wants others to see first. With the ids that the landscape has. */
public final class View extends Thing {
    /** The point of the diagram that's in the middle, and how large it is, 1 being as drawn. */
    public List<Double> camera() {
        return readList("camera", Double.class);
    }

    public View camera(List<Double> value) {
        put("camera", value);
        return this;
    }

    public Boolean dark() {
        return read("dark", Boolean.class);
    }

    public View dark(Boolean value) {
        put("dark", value);
        return this;
    }

    public String diagram() {
        return read("diagram", String.class);
    }

    public View diagram(String value) {
        put("diagram", value);
        return this;
    }

    public String flow() {
        return read("flow", String.class);
    }

    public View flow(String value) {
        put("flow", value);
        return this;
    }

    public List<Wanted> focus() {
        return readList("focus", Wanted.class);
    }

    public View focus(List<Wanted> value) {
        put("focus", value);
        return this;
    }

    public List<Wanted> hide() {
        return readList("hide", Wanted.class);
    }

    public View hide(List<Wanted> value) {
        put("hide", value);
        return this;
    }

    /** The object or connection that's selected. */
    public String select() {
        return read("select", String.class);
    }

    public View select(String value) {
        put("select", value);
        return this;
    }

    public String step() {
        return read("step", String.class);
    }

    public View step(String value) {
        put("step", value);
        return this;
    }
}
