// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A diagram without what's on it. */
public final class DiagramInfo extends Thing {
    /** How many connections are drawn on it. */
    public Long connections() {
        return read("connections", Long.class);
    }

    public DiagramInfo connections(Long value) {
        put("connections", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public DiagramInfo created(Long value) {
        put("created", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public DiagramInfo description(String value) {
        put("description", value);
        return this;
    }

    /** Empty for a landscape diagram. */
    public String domain() {
        return read("domain", String.class);
    }

    public DiagramInfo domain(String value) {
        put("domain", value);
        return this;
    }

    /** How many elements are drawn by hand. */
    public Long drawn() {
        return read("drawn", Long.class);
    }

    public DiagramInfo drawn(Long value) {
        put("drawn", value);
        return this;
    }

    /** What a deployment diagram shows. */
    public String environment() {
        return read("environment", String.class);
    }

    public DiagramInfo environment(String value) {
        put("environment", value);
        return this;
    }

    public Long flows() {
        return read("flows", Long.class);
    }

    public DiagramInfo flows(Long value) {
        put("flows", value);
        return this;
    }

    /** The group it's listed in. */
    public String group() {
        return read("group", String.class);
    }

    public DiagramInfo group(String value) {
        put("group", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public DiagramInfo id(String value) {
        put("id", value);
        return this;
    }

    /** Where the key is, if it has one. */
    public KeyPlace key() {
        return read("key", KeyPlace.class);
    }

    public DiagramInfo key(KeyPlace value) {
        put("key", value);
        return this;
    }

    /** For objects that don't lead to the first diagram inside of them, the one they do lead to. */
    public Map<String, String> landings() {
        return readMap("landings", String.class);
    }

    public DiagramInfo landings(Map<String, String> value) {
        put("landings", value);
        return this;
    }

    public Level level() {
        return read("level", Level.class);
    }

    public DiagramInfo level(Level value) {
        put("level", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public DiagramInfo name(String value) {
        put("name", value);
        return this;
    }

    /** How many objects are on it. */
    public Long objects() {
        return read("objects", Long.class);
    }

    public DiagramInfo objects(Long value) {
        put("objects", value);
        return this;
    }

    /** Its place among those of the same scope. The first one is where going into the object leads. */
    public Double order() {
        return read("order", Double.class);
    }

    public DiagramInfo order(Double value) {
        put("order", value);
        return this;
    }

    /** The object it looks into. For a whole domain that's its root, and for a landscape diagram it's an id that no object has. */
    public String scope() {
        return read("scope", String.class);
    }

    public DiagramInfo scope(String value) {
        put("scope", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public DiagramInfo updated(Long value) {
        put("updated", value);
        return this;
    }
}
