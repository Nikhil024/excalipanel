// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Connection extends Thing {
    public Long created() {
        return read("created", Long.class);
    }

    public Connection created(Long value) {
        put("created", value);
        return this;
    }

    /** Markdown. */
    public String description() {
        return read("description", String.class);
    }

    public Connection description(String value) {
        put("description", value);
        return this;
    }

    public Direction direction() {
        return read("direction", Direction.class);
    }

    public Connection direction(Direction value) {
        put("direction", value);
        return this;
    }

    /** What it's called where it was imported from. */
    public String externalId() {
        return read("externalId", String.class);
    }

    public Connection externalId(String value) {
        put("externalId", value);
        return this;
    }

    public String from() {
        return read("from", String.class);
    }

    public Connection from(String value) {
        put("from", value);
        return this;
    }

    /** What apps that look at code call it, to find it again whatever its name is. */
    public List<String> handles() {
        return readList("handles", String.class);
    }

    public Connection handles(List<String> value) {
        put("handles", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Connection id(String value) {
        put("id", value);
        return this;
    }

    /** What other programs noted about it, under names of their own. */
    public Map<String, String> labels() {
        return readMap("labels", String.class);
    }

    public Connection labels(Map<String, String> value) {
        put("labels", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public Connection links(List<Link> value) {
        put("links", value);
        return this;
    }

    /** What's written on it. Can be empty. */
    public String name() {
        return read("name", String.class);
    }

    public Connection name(String value) {
        put("name", value);
        return this;
    }

    /** What kind of a connection it is, if somebody said so. */
    public Relation relation() {
        return read("relation", Relation.class);
    }

    public Connection relation(Relation value) {
        put("relation", value);
        return this;
    }

    public Status status() {
        return read("status", Status.class);
    }

    public Connection status(Status value) {
        put("status", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public Connection tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public Connection technologies(List<String> value) {
        put("technologies", value);
        return this;
    }

    public String to() {
        return read("to", String.class);
    }

    public Connection to(String value) {
        put("to", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Connection updated(Long value) {
        put("updated", value);
        return this;
    }

    /** What it goes through, such as a queue. */
    public String via() {
        return read("via", String.class);
    }

    public Connection via(String value) {
        put("via", value);
        return this;
    }
}
