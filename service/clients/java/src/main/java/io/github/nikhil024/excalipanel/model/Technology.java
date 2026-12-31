// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Technology extends Thing {
    /** What it's for, if that isn't what the catalog says. */
    public Area area() {
        return read("area", Area.class);
    }

    public Technology area(Area value) {
        put("area", value);
        return this;
    }

    public Boolean custom() {
        return read("custom", Boolean.class);
    }

    public Technology custom(Boolean value) {
        put("custom", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public Technology description(String value) {
        put("description", value);
        return this;
    }

    /** Where its documentation is. */
    public String docs() {
        return read("docs", String.class);
    }

    public Technology docs(String value) {
        put("docs", value);
        return this;
    }

    /** A file id if it's custom, and else the name of an icon that comes with the app. */
    public String icon() {
        return read("icon", String.class);
    }

    public Technology icon(String value) {
        put("icon", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Technology id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Technology name(String value) {
        put("name", value);
        return this;
    }

    /** Where it says what's new in it. */
    public String news() {
        return read("news", String.class);
    }

    public Technology news(String value) {
        put("news", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public Technology url(String value) {
        put("url", value);
        return this;
    }

    /** What was decided about it. */
    public Verdict verdict() {
        return read("verdict", Verdict.class);
    }

    public Technology verdict(Verdict value) {
        put("verdict", value);
        return this;
    }
}
