// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** One that a landscape gets for itself. It has no picture. */
public final class NewLandscapeTechnology extends Thing {
    /** What it's for, if that isn't known by its name. */
    public Area area() {
        return read("area", Area.class);
    }

    public NewLandscapeTechnology area(Area value) {
        put("area", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public NewLandscapeTechnology description(String value) {
        put("description", value);
        return this;
    }

    /** Where its documentation is. */
    public String docs() {
        return read("docs", String.class);
    }

    public NewLandscapeTechnology docs(String value) {
        put("docs", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewLandscapeTechnology id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewLandscapeTechnology name(String value) {
        put("name", value);
        return this;
    }

    /** Where it says what's new in it. */
    public String news() {
        return read("news", String.class);
    }

    public NewLandscapeTechnology news(String value) {
        put("news", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public NewLandscapeTechnology url(String value) {
        put("url", value);
        return this;
    }

    /** What was decided about it for this landscape. */
    public Verdict verdict() {
        return read("verdict", Verdict.class);
    }

    public NewLandscapeTechnology verdict(Verdict value) {
        put("verdict", value);
        return this;
    }
}
