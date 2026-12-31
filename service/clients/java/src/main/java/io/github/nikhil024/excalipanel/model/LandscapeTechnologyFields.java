// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class LandscapeTechnologyFields extends Thing {
    public Area area() {
        return read("area", Area.class);
    }

    public LandscapeTechnologyFields area(Area value) {
        put("area", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public LandscapeTechnologyFields description(String value) {
        put("description", value);
        return this;
    }

    public String docs() {
        return read("docs", String.class);
    }

    public LandscapeTechnologyFields docs(String value) {
        put("docs", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public LandscapeTechnologyFields name(String value) {
        put("name", value);
        return this;
    }

    public String news() {
        return read("news", String.class);
    }

    public LandscapeTechnologyFields news(String value) {
        put("news", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public LandscapeTechnologyFields url(String value) {
        put("url", value);
        return this;
    }

    public Verdict verdict() {
        return read("verdict", Verdict.class);
    }

    public LandscapeTechnologyFields verdict(Verdict value) {
        put("verdict", value);
        return this;
    }
}
