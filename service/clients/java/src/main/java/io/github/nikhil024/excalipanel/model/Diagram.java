// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A view of a part of the model. Nothing gets on it by itself. */
public final class Diagram extends Thing {
    public String background() {
        return read("background", String.class);
    }

    public Diagram background(String value) {
        put("background", value);
        return this;
    }

    /** What was in view the last time. */
    public Camera camera() {
        return read("camera", Camera.class);
    }

    public Diagram camera(Camera value) {
        put("camera", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Diagram created(Long value) {
        put("created", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public Diagram description(String value) {
        put("description", value);
        return this;
    }

    /** What's drawn by hand over the objects. */
    public List<JsonNode> drawing() {
        return readList("drawing", JsonNode.class);
    }

    public Diagram drawing(List<JsonNode> value) {
        put("drawing", value);
        return this;
    }

    public Map<String, EdgeView> edges() {
        return readMap("edges", EdgeView.class);
    }

    public Diagram edges(Map<String, EdgeView> value) {
        put("edges", value);
        return this;
    }

    /** For a deployment diagram, the environment that it shows. */
    public String environment() {
        return read("environment", String.class);
    }

    public Diagram environment(String value) {
        put("environment", value);
        return this;
    }

    public String group() {
        return read("group", String.class);
    }

    public Diagram group(String value) {
        put("group", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Diagram id(String value) {
        put("id", value);
        return this;
    }

    /** Where the key is, if it's on the diagram. What it says is made from what's shown. */
    public KeyPlace key() {
        return read("key", KeyPlace.class);
    }

    public Diagram key(KeyPlace value) {
        put("key", value);
        return this;
    }

    /** For objects that don't lead to the first diagram inside them, the one they do lead to. */
    public Map<String, String> landings() {
        return readMap("landings", String.class);
    }

    public Diagram landings(Map<String, String> value) {
        put("landings", value);
        return this;
    }

    public Level level() {
        return read("level", Level.class);
    }

    public Diagram level(Level value) {
        put("level", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Diagram name(String value) {
        put("name", value);
        return this;
    }

    /** The first diagram of a scope is where going into it leads. */
    public Double order() {
        return read("order", Double.class);
    }

    public Diagram order(Double value) {
        put("order", value);
        return this;
    }

    public Map<String, Placement> placements() {
        return readMap("placements", Placement.class);
    }

    public Diagram placements(Map<String, Placement> value) {
        put("placements", value);
        return this;
    }

    /** The object it looks into: a root, a system, an app or store, or a component. For the whole landscape it's the id of that. */
    public String scope() {
        return read("scope", String.class);
    }

    public Diagram scope(String value) {
        put("scope", value);
        return this;
    }

    /** What's drawn by hand behind the objects. */
    public List<JsonNode> under() {
        return readList("under", JsonNode.class);
    }

    public Diagram under(List<JsonNode> value) {
        put("under", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Diagram updated(Long value) {
        put("updated", value);
        return this;
    }
}
