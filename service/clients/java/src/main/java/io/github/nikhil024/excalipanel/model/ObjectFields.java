// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Lists replace the ones before, and labels are changed one by one. Another parent moves it, with all that's in it. */
public final class ObjectFields extends Thing {
    public String caption() {
        return read("caption", String.class);
    }

    public ObjectFields caption(String value) {
        put("caption", value);
        return this;
    }

    public Long count() {
        return read("count", Long.class);
    }

    public ObjectFields count(Long value) {
        put("count", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public ObjectFields description(String value) {
        put("description", value);
        return this;
    }

    public Boolean external() {
        return read("external", Boolean.class);
    }

    public ObjectFields external(Boolean value) {
        put("external", value);
        return this;
    }

    public String externalId() {
        return read("externalId", String.class);
    }

    public ObjectFields externalId(String value) {
        put("externalId", value);
        return this;
    }

    public String groupParent() {
        return read("groupParent", String.class);
    }

    public ObjectFields groupParent(String value) {
        put("groupParent", value);
        return this;
    }

    public List<String> groups() {
        return readList("groups", String.class);
    }

    public ObjectFields groups(List<String> value) {
        put("groups", value);
        return this;
    }

    public List<String> handles() {
        return readList("handles", String.class);
    }

    public ObjectFields handles(List<String> value) {
        put("handles", value);
        return this;
    }

    public String icon() {
        return read("icon", String.class);
    }

    public ObjectFields icon(String value) {
        put("icon", value);
        return this;
    }

    public ObjectKind kind() {
        return read("kind", ObjectKind.class);
    }

    public ObjectFields kind(ObjectKind value) {
        put("kind", value);
        return this;
    }

    public Map<String, String> labels() {
        return readMap("labels", String.class);
    }

    public ObjectFields labels(Map<String, String> value) {
        put("labels", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public ObjectFields links(List<Link> value) {
        put("links", value);
        return this;
    }

    public Boolean locked() {
        return read("locked", Boolean.class);
    }

    public ObjectFields locked(Boolean value) {
        put("locked", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ObjectFields name(String value) {
        put("name", value);
        return this;
    }

    public String parent() {
        return read("parent", String.class);
    }

    public ObjectFields parent(String value) {
        put("parent", value);
        return this;
    }

    public List<CodePlace> places() {
        return readList("places", CodePlace.class);
    }

    public ObjectFields places(List<CodePlace> value) {
        put("places", value);
        return this;
    }

    public Status status() {
        return read("status", Status.class);
    }

    public ObjectFields status(Status value) {
        put("status", value);
        return this;
    }

    public Subtype subtype() {
        return read("subtype", Subtype.class);
    }

    public ObjectFields subtype(Subtype value) {
        put("subtype", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public ObjectFields tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public List<String> teams() {
        return readList("teams", String.class);
    }

    public ObjectFields teams(List<String> value) {
        put("teams", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public ObjectFields technologies(List<String> value) {
        put("technologies", value);
        return this;
    }
}
