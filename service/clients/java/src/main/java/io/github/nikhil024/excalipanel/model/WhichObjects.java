// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Some objects. All that's said has to fit, and of each list one. If no kinds are said it's about systems, apps, stores and components. */
public final class WhichObjects extends Thing {
    public List<String> domains() {
        return readList("domains", String.class);
    }

    public WhichObjects domains(List<String> value) {
        put("domains", value);
        return this;
    }

    /** Only what's external, or only what isn't. */
    public Boolean external() {
        return read("external", Boolean.class);
    }

    public WhichObjects external(Boolean value) {
        put("external", value);
        return this;
    }

    /** The same. */
    public List<String> groups() {
        return readList("groups", String.class);
    }

    public WhichObjects groups(List<String> value) {
        put("groups", value);
        return this;
    }

    public List<ObjectKind> kinds() {
        return readList("kinds", ObjectKind.class);
    }

    public WhichObjects kinds(List<ObjectKind> value) {
        put("kinds", value);
        return this;
    }

    /** A regular expression that's somewhere in the name. */
    public String name() {
        return read("name", String.class);
    }

    public WhichObjects name(String value) {
        put("name", value);
        return this;
    }

    /** These, and what's in them. */
    public List<String> objects() {
        return readList("objects", String.class);
    }

    public WhichObjects objects(List<String> value) {
        put("objects", value);
        return this;
    }

    /** Live if nothing is said here, with what's deprecated. What was removed is never looked at. */
    public List<Status> status() {
        return readList("status", Status.class);
    }

    public WhichObjects status(List<Status> value) {
        put("status", value);
        return this;
    }

    public List<Subtype> subtypes() {
        return readList("subtypes", Subtype.class);
    }

    public WhichObjects subtypes(List<Subtype> value) {
        put("subtypes", value);
        return this;
    }

    /** It has one of them, or something that it's in does. */
    public List<String> tags() {
        return readList("tags", String.class);
    }

    public WhichObjects tags(List<String> value) {
        put("tags", value);
        return this;
    }

    /** Who owns it, or the nearest thing that it's in and that has an owner. */
    public List<String> teams() {
        return readList("teams", String.class);
    }

    public WhichObjects teams(List<String> value) {
        put("teams", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public WhichObjects technologies(List<String> value) {
        put("technologies", value);
        return this;
    }

    /** Only what somebody or something from outside uses: a person, or what's external. */
    public Boolean usedFromOutside() {
        return read("usedFromOutside", Boolean.class);
    }

    public WhichObjects usedFromOutside(Boolean value) {
        put("usedFromOutside", value);
        return this;
    }
}
